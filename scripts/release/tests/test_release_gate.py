# ABOUTME: Check the release gate's decisions against fixed commit and tag sets.
# ABOUTME: Cover accumulation, novelty, one-release-a-day, and the tag override.
import importlib.util
from pathlib import Path
import subprocess
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location('release_gate', Path(__file__).resolve().parents[1] / 'release-gate.py')
gate = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(gate)

FIXES = [f'fix(chat): repair thing {n}' for n in range(8)]
FEATURES = ['feat(sidebar): add host load', 'feat(settings): show reuse hint']


class ReleaseGateTests(unittest.TestCase):
    def test_a_well_stocked_release_passes(self):
        decision = gate.decide('20261210.1', FIXES + FEATURES, ['v20261209.1'])
        self.assertTrue(decision['ok'], decision['reasons'])
        self.assertEqual(decision['counts']['visible'], 10)
        self.assertEqual(decision['counts']['new'], 2)

    def test_one_commit_release_is_refused(self):
        decision = gate.decide('20261210.1', ['feat(sidebar): add host load'], ['v20261209.1'])
        self.assertFalse(decision['ok'])
        self.assertIn('1 user-visible change(s)', ' '.join(decision['reasons']))

    def test_chores_never_count_toward_a_release(self):
        chores = [f'chore(ci): tidy {n}' for n in range(20)]
        decision = gate.decide('20261210.1', chores, ['v20261209.1'])
        self.assertFalse(decision['ok'])
        self.assertEqual(decision['counts']['visible'], 0)

    def test_fixes_alone_need_one_breaking_change_to_ship(self):
        refuse = gate.decide('20261210.1', FIXES, ['v20261209.1'])
        self.assertFalse(refuse['ok'])
        self.assertIn('new or faster', ' '.join(refuse['reasons']))
        allow = gate.decide('20261210.1', FIXES + ['feat!: drop the old sidebar'], ['v20261209.1'])
        self.assertTrue(allow['ok'], allow['reasons'])
        self.assertEqual(allow['counts']['breaking'], 1)

    def test_a_second_release_on_one_day_is_refused(self):
        decision = gate.decide('20261210.2', FIXES + FEATURES, ['v20261210.1', 'v20261209.4'])
        self.assertFalse(decision['ok'])
        self.assertIn('2nd release of its day', ' '.join(decision['reasons']))

    def test_the_first_release_of_a_day_stands_alone(self):
        decision = gate.decide('20261211.1', FIXES + FEATURES, ['v20261210.1', 'v20261209.4'])
        self.assertTrue(decision['ok'], decision['reasons'])

    def test_non_release_tags_are_not_release_days(self):
        decision = gate.decide('20261210.1', FIXES + FEATURES,
                               ['v20261210.1', 'ios-0.1-build.2026121001'])
        self.assertTrue(decision['ok'], decision['reasons'])

    def test_a_tag_trailer_releases_ahead_of_the_gate(self):
        message = 'Spaceport macOS preview 20261210.1\n\nRelease-Gate-Override: fixes a login crash\n'
        self.assertEqual(gate.override_reason(message), 'fixes a login crash')
        self.assertIsNone(gate.override_reason('Spaceport macOS preview 20261210.1'))
        self.assertIsNone(gate.override_reason('Release-Gate-Override:   '))

    def test_a_refusal_names_every_failing_rule(self):
        decision = gate.decide('20261210.3', ['fix(chat): one'], ['v20261210.1', 'v20261210.2'])
        self.assertEqual(len(decision['reasons']), 3)
        shown = gate.report('20261210.3', decision)
        for phrase in ('user-visible change(s)', 'new or faster', 'already shipped', 'Override'):
            self.assertIn(phrase, shown)

    def test_an_empty_override_does_not_borrow_the_next_trailer(self):
        message = 'preview 20261210.1\n\nRelease-Gate-Override:\n\nSigned-off-by: Someone <a@example.invalid>\n'
        self.assertIsNone(gate.override_reason(message))
        self.assertIsNone(gate.override_reason('Release-Gate-Override: \nSigned-off-by: x'))
        self.assertEqual(gate.override_reason('Release-Gate-Override:\tfixes a crash\n'), 'fixes a crash')

    def test_repeated_subjects_count_as_separate_commits(self):
        repeated = ['feat: improve navigation'] * 2 + ['fix: repair navigation'] * 6
        decision = gate.decide('20261210.1', repeated, ['v20261209.1'])
        self.assertTrue(decision['ok'], decision['reasons'])
        self.assertEqual(decision['counts'], dict(visible=8, new=2, breaking=0))

    def test_a_breaking_footer_or_breaking_chore_lets_fixes_ship(self):
        for breaking in ('fix(api): change y\n\nBREAKING CHANGE: the y flag is gone',
                         'chore: rename the config\n\nBREAKING-CHANGE: move your config file',
                         'chore!: drop the old config path'):
            with self.subTest(breaking=breaking):
                decision = gate.decide('20261210.1', FIXES[:7] + [breaking], ['v20261209.1'])
                self.assertTrue(decision['ok'], decision['reasons'])
                self.assertEqual(decision['counts']['visible'], 8)
                self.assertEqual(decision['counts']['breaking'], 1)

    def test_a_breaking_mention_in_a_body_line_is_not_a_footer(self):
        self.assertFalse(gate.is_breaking('fix: words\n\nThis avoids a BREAKING CHANGE: none here'))

    def test_ordinals_read_naturally(self):
        self.assertEqual([gate.ordinal(n) for n in (1, 2, 3, 4, 11, 12, 13, 21)], 
                         ['1st', '2nd', '3rd', '4th', '11th', '12th', '13th', '21st'])

    def test_breaking_syntax_is_read_from_the_subject(self):
        self.assertTrue(gate.is_breaking('feat!: drop x'))
        self.assertTrue(gate.is_breaking('fix(api)!: change y'))
        self.assertFalse(gate.is_breaking('fix(api): change y'))
        self.assertEqual(gate.classify('perf(render): faster'), 'perf')
        self.assertIsNone(gate.classify('docs: words'))
        self.assertIsNone(gate.classify('no conventional prefix'))


class ReleaseGateGitTests(unittest.TestCase):
    """The gate over a real repository: history, tags and the override trailer."""

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='spaceport-gate-')
        self.addCleanup(self.temp.cleanup)
        self.repo = Path(self.temp.name)
        self.git('init', '-b', 'main')
        self.git('config', 'user.name', 'Release gate test')
        self.git('config', 'user.email', 'release@example.invalid')

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.repo), *args], text=True).strip()

    def commit(self, subject):
        self.git('commit', '--allow-empty', '-m', subject)
        return self.git('rev-parse', 'HEAD')

    def test_history_between_release_tags_decides(self):
        self.commit('feat: the release that shipped')
        self.git('tag', '-a', 'v20261209.1', '-m', 'preview 20261209.1')
        for subject in FIXES + FEATURES:
            self.commit(subject)
        decision = gate.check(self.repo, '20261210.1', self.git('rev-parse', 'HEAD'))
        self.assertTrue(decision['ok'], decision['reasons'])
        self.assertEqual(decision['base'], 'v20261209.1')
        self.assertEqual(decision['counts']['visible'], 10)

    def test_the_previous_release_is_the_newest_reachable_tag(self):
        self.commit('chore: start')
        self.git('tag', '-a', 'v20261201.1', '-m', 'preview 20261201.1')
        older = self.git('rev-parse', 'HEAD')
        for subject in FIXES + FEATURES:
            self.commit(subject)
        self.git('tag', '-a', 'v20261205.1', '-m', 'preview 20261205.1')
        after = self.commit('fix(chat): after the second release')
        self.assertEqual(gate.previous_release(self.repo, after, '20261210.1'), 'v20261205.1')
        self.assertEqual(gate.previous_release(self.repo, older, '20261210.1'), 'v20261201.1')

    def test_an_annotated_tag_override_releases_a_thin_release(self):
        tip = self.commit('fix(chat): one fix')
        self.git('tag', '-a', 'v20261210.1', '-m', 'preview 20261210.1\n\nRelease-Gate-Override: urgent login fix')
        decision = gate.check(self.repo, '20261210.1', tip)
        self.assertTrue(decision['ok'])
        self.assertEqual(decision['override'], 'urgent login fix')
        self.assertIn('Override accepted: urgent login fix', gate.report('20261210.1', decision, decision['override']))

    def test_a_lightweight_tag_cannot_override_through_its_commit_message(self):
        tip = self.commit('fix(chat): one fix\n\nRelease-Gate-Override: smuggled in the commit')
        self.git('tag', 'v20261210.1')
        decision = gate.check(self.repo, '20261210.1', tip)
        self.assertFalse(decision['ok'])
        self.assertIsNone(decision['override'])

    def test_a_breaking_footer_in_history_is_read_from_the_body(self):
        self.commit('feat: the release that shipped')
        self.git('tag', '-a', 'v20261209.1', '-m', 'preview 20261209.1')
        for subject in FIXES[:7]:
            self.commit(subject)
        tip = self.commit('fix(api): change y\n\nBREAKING CHANGE: the y flag is gone')
        decision = gate.check(self.repo, '20261210.1', tip)
        self.assertTrue(decision['ok'], decision['reasons'])
        self.assertEqual(decision['counts']['breaking'], 1)


if __name__ == '__main__':
    unittest.main()
