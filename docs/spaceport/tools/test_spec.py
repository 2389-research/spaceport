# ABOUTME: Exercise the plan validator and command-line reports.
# ABOUTME: Check independent runtime evidence and captured protocol shapes.
"""Specification-tool tests only. These do not run Spaceport or Herdr."""
from __future__ import annotations
import copy
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
import spec


class SpecificationToolsTests(unittest.TestCase):
    def test_duplicate_keys_are_rejected(self):
        with self.assertRaises(ValueError):
            json.loads('{"x":1,"x":2}',object_pairs_hook=spec.unique_object)

    def test_nonfinite_json_is_rejected(self):
        with self.assertRaises(ValueError):
            json.loads('{"x":NaN}',parse_constant=spec.reject_constant)

    def test_duplicate_ids_are_rejected(self):
        with self.assertRaises(ValueError):
            spec.index([{'id':'A'},{'id':'A'}],'fixture')

    def test_cycles_are_rejected(self):
        with self.assertRaises(ValueError):
            spec.validate_graph({'A':{'depends_on':['B']},'B':{'depends_on':['A']}})

    def test_missing_prerequisites_are_rejected(self):
        with self.assertRaises(ValueError):
            spec.validate_graph({'A':{'depends_on':['missing']}})

    def test_acyclic_graph_is_accepted(self):
        spec.validate_graph({'A':{'depends_on':[]},'B':{'depends_on':['A']}})

    def test_packet_rejects_unknown_task(self):
        with self.assertRaises(ValueError):
            spec.task_packet(spec.ROOT,'DOES-NOT-EXIST')

    def test_packet_refuses_silent_truncation(self):
        with self.assertRaises(ValueError):
            spec.task_packet(spec.ROOT,'T00',100)

    def test_packet_contains_required_context(self):
        packet=spec.task_packet(spec.ROOT,'T00')
        self.assertIn('SP-025',packet)
        self.assertIn('input_sha256',packet)
        self.assertIn('No broad code deletion',packet)
        self.assertIn('"legs": {',packet)
        self.assertIn('"herdr1": {',packet)
        self.assertNotIn('All application scenarios begin not_run',packet)

    def test_all_packets_fit_default_budget(self):
        for task in spec.registries(spec.ROOT)['tasks']:
            self.assertLessEqual(len(spec.task_packet(spec.ROOT,task).encode()),65536)

    def test_input_change_changes_hash(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            (root/'a.md').write_text('first')
            before=spec.input_hashes(root)
            (root/'a.md').write_text('second')
            self.assertNotEqual(before,spec.input_hashes(root))

    def test_read_rejects_path_escape(self):
        with self.assertRaises(ValueError):
            spec.text(spec.ROOT,'../build_spaceport_spec.py')

    def test_evidence_must_name_an_existing_file(self):
        with tempfile.TemporaryDirectory() as raw:
            root=Path(raw)
            (root/'evidence').mkdir()
            (root/'evidence/run.md').write_text('ok',encoding='utf-8')
            spec.validate_evidence(root,{'id':'A','evidence':['evidence/run.md']})
            with self.assertRaises(ValueError) as missing:
                spec.validate_evidence(root,{'id':'A','evidence':['evidence/gone.md']})
            self.assertIn('A',str(missing.exception))
            self.assertIn('evidence/gone.md',str(missing.exception))
            with self.assertRaises(ValueError):
                spec.validate_evidence(root,{'id':'A','evidence':['../outside.md']})

    def leg(self,status,evidence=()):
        return {'status':status,'evidence':list(evidence)}

    def scenario(self,herdr1,core):
        return {'id':'A01','legs':{'herdr1':herdr1,'core':core}}

    def test_scenario_without_a_leg_is_rejected(self):
        scenario=self.scenario(self.leg('not_run'),self.leg('not_run'))
        del scenario['legs']['core']
        with self.assertRaises(ValueError) as missing:
            spec.validate_acceptance_record(spec.ROOT,scenario)
        self.assertIn('core',str(missing.exception))

    def test_pre_leg_flat_status_is_not_backward_compatible(self):
        scenario=self.scenario(self.leg('not_run'),self.leg('not_run'))
        scenario['status']='not_run'
        scenario['evidence']=[]
        with self.assertRaises(ValueError) as flat:
            spec.validate_acceptance_record(spec.ROOT,scenario)
        self.assertIn('flat status/evidence',str(flat.exception))

    def test_passed_leg_without_evidence_is_rejected(self):
        with self.assertRaises(ValueError) as missing:
            spec.validate_acceptance_record(spec.ROOT,self.scenario(self.leg('passed'),self.leg('not_run')))
        self.assertIn('A01.herdr1',str(missing.exception))

    def test_unknown_leg_status_is_rejected(self):
        with self.assertRaises(ValueError) as invalid:
            spec.validate_acceptance_record(spec.ROOT,self.scenario(self.leg('done'),self.leg('not_run')))
        self.assertIn('A01.herdr1',str(invalid.exception))

    def test_unknown_leg_name_is_rejected(self):
        scenario=self.scenario(self.leg('not_run'),self.leg('not_run'))
        scenario['legs']['herdr2']=self.leg('not_run')
        with self.assertRaises(ValueError) as unknown:
            spec.validate_acceptance_record(spec.ROOT,scenario)
        self.assertIn('herdr2',str(unknown.exception))

    def test_leg_evidence_must_name_an_existing_file(self):
        with self.assertRaises(ValueError) as missing:
            spec.validate_acceptance_record(
                spec.ROOT,self.scenario(self.leg('not_run'),self.leg('failed',['evidence/gone.md'])))
        self.assertIn('A01.core',str(missing.exception))

    def test_one_executed_leg_does_not_execute_the_other(self):
        scenario=self.scenario(self.leg('passed',['evidence/t00-baseline.md']),self.leg('not_run'))
        spec.validate_acceptance_record(spec.ROOT,scenario)
        self.assertEqual(spec.executed_legs(scenario),['herdr1'])

    def test_rex_mobile_results_are_independent(self):
        scenario = {'id': 'RX21', 'platforms': 'mobile', 'legs': {
            'rex.ios': self.leg('passed', ['evidence/rex-r0.md']),
            'rex.android': self.leg('not_run')}}
        spec.validate_acceptance_record(spec.ROOT, scenario)
        self.assertEqual(spec.executed_legs(scenario), ['rex.ios'])
        self.assertTrue(spec.scenario_matches(scenario, {'not_run'}))
        for platforms, legs in [
            ('mobile', {'rex.ios': self.leg('not_run')}),
            ('mobile', {**scenario['legs'], 'rex.macos': self.leg('not_run')}),
            ('mobile', {**scenario['legs'], 'rex.android': self.leg('passed')}),
            ('mobile', {**scenario['legs'], 'rex.android': self.leg('unsupported')}),
            ('desktop', scenario['legs']), ('watch', scenario['legs']),
            (None, self.scenario(self.leg('not_run'), self.leg('not_run'))['legs']),
        ]:
            with self.subTest(platforms=platforms, legs=legs), self.assertRaises(ValueError):
                spec.validate_acceptance_record(spec.ROOT, dict(scenario, platforms=platforms, legs=legs))

    def test_rex_cannot_replace_a_herdr_scenario(self):
        with self.assertRaises(ValueError):
            spec.validate_acceptance_record(spec.ROOT, {'id': 'A01', 'platforms': 'mobile',
                'legs': {'rex.ios': self.leg('not_run'), 'rex.android': self.leg('not_run')}})

    def test_rex_report_lists_only_applicable_platforms(self):
        result = subprocess.run([sys.executable, str(spec.ROOT/'tools/spec.py'), 'scenarios'],
                                capture_output=True, text=True, check=True)
        mobile = [line for line in result.stdout.splitlines() if 'RX21 ' in line]
        self.assertTrue(mobile)
        self.assertIn('rex.ios=', mobile[0])
        self.assertIn('rex.android=', mobile[0])
        self.assertNotIn('rex.macos=', mobile[0])
        self.assertIn('rex.macos:', result.stdout)

    def test_rex_snapshot_and_events_match_the_captured_status_schema(self):
        from jsonschema import Draft202012Validator
        capture = spec.load(spec.ROOT/'evidence/rex-revision-31.json')
        schemas = capture['schemas']
        for method in schemas.values():
            for schema in method.values():
                Draft202012Validator.check_schema(schema)
        for name, reply in capture['results'].items():
            Draft202012Validator(schemas[name]['output_schema']).validate(reply)
        status = schemas['com.superlogical.terminal.program_status']['output_schema']
        records = Draft202012Validator(status)
        records.validate(capture['after'])
        self.assertFalse(records.is_valid(capture['lua_empty']))
        current = {}
        for event in capture['events']:
            block = event['payload']['event']['payload']
            update = block['payload']
            if block['name'] == 'program_status_changed':
                current[update['id']] = update['record']
                records.validate({'records': [update['record']]})
            else:
                self.assertEqual(block['name'], 'program_status_removed')
                for key in update['ids']:
                    del current[key]
        self.assertEqual(current, {r.get('id', ''): r for r in capture['after']['records']})

    def test_scenario_report_finds_missing_platform_evidence(self):
        with tempfile.TemporaryDirectory() as raw:
            root = Path(raw)
            (root/'plan').mkdir()
            for source in (spec.ROOT/'plan').glob('*.json'):
                (root/'plan'/source.name).write_bytes(source.read_bytes())
            (root/'SPEC.md').write_bytes((spec.ROOT/'SPEC.md').read_bytes())
            registry = root/'plan/acceptance.json'
            data = spec.load(registry)
            scenario = next(s for s in data['scenarios'] if s['id'] == 'RX21')
            scenario['legs']['rex.ios'] = self.leg('failed', ['evidence/missing.md'])
            registry.write_text(json.dumps(data))
            self.assertIn('rex.ios: evidence/missing.md', spec.scenario_view(root)['broken']['RX21'])

    def journey_root(self):
        temporary=tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root=Path(temporary.name)
        (root/'evidence/acp-journey-pi/logs').mkdir(parents=True)
        (root/'evidence/acp-journey-pi.md').write_text('ok',encoding='utf-8')
        return root

    def journey_cell(self,over=None):
        outcomes={step:'blocked' for step in spec.JOURNEY_STEPS}
        outcomes.update({'launch':'passed','approval':'unsupported','recover_unknown':'not_run'})
        cell={'id':'pi-macos','adapter':'pi','version':'1.10.0','runtime':'sheprd-acp pi',
              'platform':'macos-15.7.1-arm64','commit':'16ba241c18','fixture':'/tmp/x',
              'command':'python3 run.py','evidence':['evidence/acp-journey-pi.md'],
              'captures':'evidence/acp-journey-pi/logs','qualified':False,'outcomes':outcomes}
        cell.update(over or {})
        return cell

    def journey_block(self,cell=None,unqualified=None):
        cell=cell or self.journey_cell()
        if unqualified is None:
            unqualified=[{'cell':cell['id'],'adapter':cell['adapter'],'platform':cell['platform'],
                          'version':cell['version'],
                          'blocked_steps':[s for s in spec.JOURNEY_STEPS if cell['outcomes'][s]=='blocked'],
                          'not_run_steps':[s for s in spec.JOURNEY_STEPS if cell['outcomes'][s]=='not_run'],
                          'reason':'no disposable credential'}]
        return {'schema':'cells','steps':list(spec.JOURNEY_STEPS),'cells':[cell],'unqualified':unqualified}

    def test_a_journey_cell_cannot_claim_qualified_with_a_blocked_step(self):
        cell=self.journey_cell({'qualified':True})
        with self.assertRaises(ValueError) as wrong:
            spec.validate_adapter_journeys(self.journey_root(),self.journey_block(cell))
        self.assertIn('qualified',str(wrong.exception))

    def test_a_qualified_journey_cell_passes_with_only_passed_and_unsupported_steps(self):
        outcomes={step:'passed' for step in spec.JOURNEY_STEPS}
        outcomes['approval']='unsupported'
        cell=self.journey_cell({'outcomes':outcomes,'qualified':True})
        spec.validate_adapter_journeys(self.journey_root(),self.journey_block(cell,[]))

    def test_a_non_qualified_journey_cell_must_be_listed_unqualified(self):
        with self.assertRaises(ValueError) as missing:
            spec.validate_adapter_journeys(self.journey_root(),self.journey_block(unqualified=[]))
        self.assertIn('unqualified',str(missing.exception))

    def test_unsupported_is_a_journey_status_distinct_from_not_run_and_passed(self):
        root=self.journey_root()
        spec.validate_adapter_journeys(root,self.journey_block(self.journey_cell()))
        bad=self.journey_cell({'outcomes':{**self.journey_cell()['outcomes'],'approval':'supported'}})
        with self.assertRaises(ValueError) as unknown:
            spec.validate_adapter_journeys(root,self.journey_block(bad))
        self.assertIn('approval',str(unknown.exception))

    def test_a_passed_journey_step_needs_an_evidence_file(self):
        bad=self.journey_cell({'evidence':[]})
        with self.assertRaises(ValueError) as missing:
            spec.validate_adapter_journeys(self.journey_root(),self.journey_block(bad))
        self.assertIn('evidence',str(missing.exception))

    def test_a_journey_cell_evidence_must_be_a_file_here(self):
        bad=self.journey_cell({'evidence':['evidence/gone.md']})
        with self.assertRaises(ValueError) as missing:
            spec.validate_adapter_journeys(self.journey_root(),self.journey_block(bad))
        self.assertIn('pi-macos',str(missing.exception))

    def test_an_unqualified_entry_steps_must_match_its_cell_outcomes(self):
        cell=self.journey_cell()
        wrong=[{'cell':cell['id'],'adapter':cell['adapter'],'platform':cell['platform'],
                'version':cell['version'],'blocked_steps':[],
                'not_run_steps':['recover_unknown'],'reason':'no disposable credential'}]
        with self.assertRaises(ValueError) as disagree:
            spec.validate_adapter_journeys(self.journey_root(),self.journey_block(cell,wrong))
        self.assertIn('disagree',str(disagree.exception))

    def test_an_unrun_combination_marks_every_step_not_run(self):
        root=self.journey_root()
        cell=self.journey_cell()
        listed=self.journey_block(cell)['unqualified']
        unrun={'cell':'','adapter':'pi','platform':'linux-x86_64','version':'',
               'blocked_steps':[],'not_run_steps':list(spec.JOURNEY_STEPS),
               'reason':'journey not run on this platform'}
        spec.validate_adapter_journeys(root,self.journey_block(cell,listed+[unrun]))
        bad={**unrun,'blocked_steps':['launch']}
        with self.assertRaises(ValueError) as wrong:
            spec.validate_adapter_journeys(root,self.journey_block(cell,listed+[bad]))
        self.assertIn('not_run',str(wrong.exception))

    def test_unknown_outcome_cannot_be_retry_safe(self):
        from jsonschema import Draft202012Validator
        schema=spec.load(spec.ROOT/'contracts/control.schema.json')
        example=spec.load(spec.ROOT/'examples/unknown-outcome.json')
        bad=copy.deepcopy(example); bad['retry_safe']=True
        self.assertFalse(Draft202012Validator(schema).is_valid(bad))

    def test_observed_outcome_needs_evidence(self):
        from jsonschema import Draft202012Validator
        schema=spec.load(spec.ROOT/'contracts/control.schema.json')
        example=spec.load(spec.ROOT/'examples/unknown-outcome.json')
        bad=copy.deepcopy(example); bad['state']='observed';bad['evidence']=[]
        self.assertFalse(Draft202012Validator(schema).is_valid(bad))

    def test_investigation_can_complete_with_recorded_open_gap(self):
        task={'id':'T','status':'done','evidence':['documented findings'],
              'gaps':['G'],'must_close_gaps':[]}
        spec.validate_task_completion(task,{'G':{'status':'open'}})

    def test_parity_task_cannot_complete_with_open_gap(self):
        task={'id':'T','status':'done','evidence':['source notes'],
              'gaps':['G'],'must_close_gaps':['G']}
        with self.assertRaises(ValueError):
            spec.validate_task_completion(task,{'G':{'status':'open'}})

    def test_done_task_requires_evidence(self):
        task={'id':'T','status':'done','evidence':[],
              'gaps':[],'must_close_gaps':[]}
        with self.assertRaises(ValueError):
            spec.validate_task_completion(task,{})

    def test_skipped_schema_is_reported_not_run(self):
        report=spec.validate(spec.ROOT,require_schema=False)
        self.assertEqual(report['schema_validation'],'not_run')
        self.assertEqual(report['schema_examples'],0)

    def test_environment_is_not_a_specification_input(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); (root/'.venv').mkdir()
            (root/'.venv'/'installed.json').write_text('not specification JSON')
            (root/'SPEC.md').write_text('fixture')
            self.assertEqual(list(spec.input_hashes(root)), ['SPEC.md'])

    def test_hashing_rejects_symlink_inputs(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); (root/'alias').symlink_to('/etc/passwd')
            with self.assertRaises(ValueError):
                spec.input_hashes(root)

    def test_full_package(self):
        report=spec.validate(spec.ROOT)
        self.assertEqual(report['result'],'passed')
        journeys=spec.load(spec.ROOT/'plan/acceptance.json')['adapter_journeys']['cells']
        self.assertEqual(report['adapter_journey_cells'],len(journeys))
        self.assertEqual(report['adapter_journey_cells_qualified'],
                         sum(1 for cell in journeys if cell['qualified']))
        for cell in journeys:
            self.assertIn(cell['adapter'],spec.JOURNEY_ADAPTERS)
            self.assertEqual(set(cell['outcomes']),set(spec.JOURNEY_STEPS))
        scenarios=spec.load(spec.ROOT/'plan/acceptance.json')['scenarios']
        executed=sum(bool(spec.executed_legs(item)) for item in scenarios)
        self.assertEqual(report['application_scenarios_executed'],executed)
        self.assertEqual(report['application_legs_executed'],
                         sum(len(spec.executed_legs(item)) for item in scenarios))
        for item in scenarios:
            if not item['id'].startswith('RX'):
                self.assertEqual(set(item['legs']), {'herdr1', 'core'})

    def test_runnable_task_needs_started_prerequisites(self):
        tasks={'A':{'id':'A','status':'done','depends_on':[]},
               'B':{'id':'B','status':'in_progress','depends_on':['A']},
               'C':{'id':'C','status':'not_started','depends_on':['B']},
               'D':{'id':'D','status':'blocked','depends_on':['A']},
               'E':{'id':'E','status':'not_started','depends_on':['D']}}
        self.assertEqual(spec.runnable_tasks(tasks),{'A','B','C'})

    def test_shared_scenario_owners_keep_plan_order(self):
        tasks={'T01':{'id':'T01','acceptance':['A01','A02']},'T02':{'id':'T02','acceptance':['A02']}}
        self.assertEqual(spec.scenario_owners(tasks),{'A01':['T01'],'A02':['T01','T02']})

    def test_broken_evidence_names_missing_and_escaping_paths(self):
        with tempfile.TemporaryDirectory() as raw:
            root=Path(raw)
            (root/'evidence').mkdir()
            (root/'evidence/run.md').write_text('ok',encoding='utf-8')
            self.assertEqual(spec.broken_evidence(root,{'id':'A','evidence':['evidence/run.md']}),[])
            self.assertEqual(spec.broken_evidence(root,{'id':'A','evidence':['evidence/gone.md','../outside.md']}),
                             ['evidence/gone.md','../outside.md'])

    def test_scenarios_view_covers_every_scenario_once(self):
        view=spec.scenario_view(spec.ROOT)
        acceptance=spec.registries(spec.ROOT)['acceptance']
        listed=[s['id'] for group in view['groups'] for s in group['scenarios']]
        listed+=[s['id'] for s in view['unassigned']]
        self.assertEqual(sorted(listed),sorted(acceptance))
        self.assertEqual(view['total'],len(acceptance))
        self.assertEqual(sum(view['counts'].values()),sum(len(s['legs']) for s in acceptance.values()))
        for name in {leg for s in acceptance.values() for leg in s['legs']}:
            self.assertEqual(sum(v for k,v in view['counts'].items() if k.startswith(f'{name}:')),
                             sum(name in s['legs'] for s in acceptance.values()))

    def scenario_report_view(self,runnable=True):
        task={'id':'T01','title':'Task one','status':'in_progress'}
        not_run={'status':'not_run','evidence':[]}
        pending={'id':'A01','title':'One','requirements':['SP-001'],
                 'legs':{'herdr1':not_run,'core':dict(not_run)}}
        passed_leg={'status':'passed','evidence':[]}
        passed={'id':'A02','title':'Two','requirements':['SP-002'],
                'legs':{'herdr1':dict(passed_leg),'core':dict(passed_leg)}}
        return {'counts':{'herdr1:not_run':1,'herdr1:passed':1,'herdr1:failed':0,'herdr1:blocked':0,
                          'core:not_run':1,'core:passed':1,'core:failed':0,'core:blocked':0},
                'total':2,
                'broken':{'A02':['evidence/gone.md']},'owners':{'A01':['T01'],'A02':['T01','T02']},
                'listed':{'A01':'T01','A02':'T01'},
                'runnable':1 if runnable else 0,'tasks':1,
                'groups':[{'task':task,'scenarios':[pending,passed],'runnable':runnable}],
                'unassigned':[]}

    def test_scenarios_report_groups_by_task_with_requirements(self):
        report=spec.scenario_report(self.scenario_report_view())
        self.assertIn('herdr1:not_run 1',report)
        self.assertIn('herdr1:passed 1',report)
        self.assertIn('core:not_run 1',report)
        self.assertIn('core:passed 1',report)
        self.assertIn('T01 — Task one',report)
        self.assertIn('SP-001',report)
        self.assertIn('also T02',report)

    def test_scenarios_report_flags_broken_evidence(self):
        report=spec.scenario_report(self.scenario_report_view())
        self.assertIn('Evidence references that are not files here: 1',report)
        self.assertIn('A02 (T01, T02): evidence/gone.md',report)
        self.assertIn('[evidence not a file: evidence/gone.md]',report)

    def test_scenarios_report_status_filter_hides_other_statuses(self):
        report=spec.scenario_report(self.scenario_report_view(),{'passed'})
        self.assertIn('A02',report)
        self.assertNotIn('A01  herdr1=not_run',report)
        self.assertIn('No scenario matches the requested filter.',
                      spec.scenario_report(self.scenario_report_view(),set()))

    def test_scenarios_next_keeps_only_runnable_not_run(self):
        report=spec.scenario_report(self.scenario_report_view(),next_only=True)
        self.assertIn('Next runnable scenario: A01 — One (T01)',report)
        self.assertIn('A01  herdr1=not_run',report)
        self.assertNotIn('A02  herdr1=passed',report)
        blocked=spec.scenario_report(self.scenario_report_view(False),next_only=True)
        self.assertIn('No runnable not_run scenario remains.',blocked)
        self.assertNotIn('A01  herdr1=not_run',blocked)
        self.assertIn('No scenario matches the requested filter.',
                      spec.scenario_report(self.scenario_report_view(),{'passed'},next_only=True))

    def test_next_lists_every_scenario_a_runnable_task_can_run(self):
        tasks=spec.registries(spec.ROOT)['tasks']
        acceptance=spec.registries(spec.ROOT)['acceptance']
        owners=spec.scenario_owners(tasks)
        runnable=spec.runnable_tasks(tasks)
        wanted={key for key,scenario in acceptance.items()
                if spec.scenario_matches(scenario,{'not_run'})
                and any(owner in runnable for owner in owners[key])}
        report=spec.scenario_report(spec.scenario_view(spec.ROOT,next_only=True),next_only=True)
        for key in wanted:
            self.assertIn(key,report)

    def test_scenario_status_parsing(self):
        self.assertIsNone(spec.parse_statuses(None))
        self.assertEqual(spec.parse_statuses(['passed,blocked']),{'passed','blocked'})
        self.assertEqual(spec.parse_statuses(['passed','failed']),{'passed','failed'})
        with self.assertRaises(ValueError):
            spec.parse_statuses(['nope'])
        with self.assertRaises(ValueError):
            spec.parse_statuses([','])

    def test_scenarios_strict_exits_nonzero_only_while_not_run(self):
        pending=spec.registries(spec.ROOT)['acceptance']
        remaining=sum(spec.scenario_matches(s,{'not_run'}) for s in pending.values())
        result=subprocess.run([sys.executable,str(spec.ROOT/'tools/spec.py'),'scenarios','--strict'],
                              capture_output=True,text=True,check=False)
        self.assertEqual(result.returncode,1 if remaining else 0)
        if remaining:
            self.assertIn(f'Acceptance gate: {remaining} scenarios are not_run',result.stderr)
        plain=subprocess.run([sys.executable,str(spec.ROOT/'tools/spec.py'),'scenarios'],
                             capture_output=True,text=True,check=False)
        self.assertEqual(plain.returncode,0)

    def test_strict_follows_the_filter_it_reports(self):
        def scenarios(*args):
            return subprocess.run([sys.executable,str(spec.ROOT/'tools/spec.py'),'scenarios',*args],
                                  capture_output=True,text=True,check=False)
        # A leg-aware gate: a scenario shown under a filter still gates while any
        # of its legs is not_run, even if another leg already passed.
        def gate_pending(statuses):
            return sum(spec.scenario_matches(s,statuses) and spec.scenario_matches(s,{'not_run'})
                       for s in spec.registries(spec.ROOT)['acceptance'].values())
        passed=scenarios('--status','passed','--strict')
        self.assertEqual(passed.returncode,1 if gate_pending({'passed'}) else 0)
        remaining=gate_pending({'not_run'})
        pending=scenarios('--status','not_run','--strict')
        self.assertEqual(pending.returncode,1 if remaining else 0)


if __name__=='__main__':
    unittest.main(verbosity=2)
