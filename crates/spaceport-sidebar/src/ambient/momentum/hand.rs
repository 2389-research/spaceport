//! The hand itself: what the ambient view keeps of a thrown scene between frames,
//! the window's pointer events that move it, and the clock it runs on. The figures
//! and the air it moves are beside this file and need no window.

use super::{Air, Hand, Kind, Whirl, air::Weather, body::Body};
use crate::ambient::draw::Clip;
use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Window,
};
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

/// One step of the simulation, in seconds: short enough for its stiffest spring.
const STEP: f32 = 1. / 240.;
/// The most time one frame catches up on, so a window that was hidden does not
/// run its whole absence at once.
const CATCH_UP: Duration = Duration::from_millis(50);
/// How far a press may wander and still be a click, as the gap counts it.
const SLOP: f32 = 6.;

/// The hand between frames: where the scene has felt it and where it is now.
#[derive(Clone, Copy, Debug)]
struct Hold {
    from: (f32, f32),
    felt: (f32, f32),
    at: (f32, f32),
    /// The button is up, and the scene has yet to feel the last of the throw.
    leaving: bool,
}

enum Scene {
    Turning(Body),
    Blowing(Box<Weather>),
}

struct State {
    scene: Scene,
    hold: Option<Hold>,
    /// Where the press landed, in window pixels, while the button is down.
    press: Option<Point<Pixels>>,
    /// The last press moved the scene or caught it, so it is no click.
    played: bool,
    /// The farthest the last press wandered, in window pixels.
    strayed: f32,
    /// The time the last frame moved the scene on to.
    clock: Option<Instant>,
    /// The time still owed to the scene, less than one step.
    owed: f32,
}

/// One scene's motion and the hand on it. Every clone shares the same state.
#[derive(Clone)]
pub struct Momentum {
    kind: Kind,
    reduced: bool,
    state: Rc<RefCell<State>>,
    /// Draws the view again, for a held frame that must follow the hand.
    moved: Rc<dyn Fn(&mut App)>,
}

impl Momentum {
    /// A still scene of `kind`, which draws again through `moved` when `reduced`
    /// motion leaves it no frames of its own.
    pub fn new(kind: Kind, reduced: bool, moved: impl Fn(&mut App) + 'static) -> Self {
        let feel = kind.feel();
        let scene = match kind {
            Kind::Towers => Scene::Turning(Body::new(feel, -230.)),
            Kind::Specimen => Scene::Turning(Body::new(feel, -150.)),
            Kind::Garden => Scene::Blowing(Box::new(Weather::new(feel))),
        };
        Self {
            kind,
            reduced,
            state: Rc::new(RefCell::new(State {
                scene,
                hold: None,
                press: None,
                played: false,
                strayed: 0.,
                clock: None,
                owed: 0.,
            })),
            moved: Rc::new(moved),
        }
    }

    /// Whether this is the motion `kind` needs under `reduced` motion.
    pub fn suits(&self, kind: Kind, reduced: bool) -> bool {
        self.kind == kind && self.reduced == reduced
    }

    /// Whether the last press threw the scene or caught it, rather than clicking.
    pub fn played(&self) -> bool {
        self.state.borrow().played
    }

    /// The farthest the last press wandered from where it landed, in pixels.
    pub fn strayed(&self) -> f32 {
        self.state.borrow().strayed
    }

    /// Whether nothing is moving and no hand is on the scene.
    pub fn at_rest(&self) -> bool {
        self.state.borrow().at_rest()
    }

    /// How a turning scene stands now; a still one for the garden.
    pub fn whirl(&self) -> Whirl {
        match &self.state.borrow().scene {
            Scene::Turning(body) => body.whirl(),
            Scene::Blowing(_) => Whirl::default(),
        }
    }

    /// The garden's air now, or `None` for a scene that turns.
    pub fn air(&self) -> Option<Rc<Air>> {
        match &self.state.borrow().scene {
            Scene::Turning(_) => None,
            Scene::Blowing(weather) => Some(Rc::new(weather.air())),
        }
    }

    /// The closed hand while the scene is being dragged.
    pub fn cursor(&self) -> Option<CursorStyle> {
        let state = self.state.borrow();
        (state.press.is_some() && state.played).then_some(CursorStyle::ClosedHand)
    }

    /// Moves the scene on to `now`, the time the app's animations read.
    pub fn advance(&self, now: Instant) {
        self.state.borrow_mut().advance(now, self.reduced);
    }

    /// Lets the hand go: a frame with no gap has nothing to hold.
    pub fn idle(&self) {
        let mut state = self.state.borrow_mut();
        state.press = None;
        state.hold = None;
    }

    /// Takes the pointer for one frame. `gap` is the frame's box in window pixels,
    /// `clip` the same box on the panel and `scale` the pixels in one of the
    /// stage's units. A press is left alone while `covered` says an open menu or
    /// gallery owns it.
    pub fn watch(
        &self,
        gap: Bounds<Pixels>,
        clip: Clip,
        scale: f32,
        covered: Rc<dyn Fn(&mut App) -> bool>,
        window: &mut Window,
    ) {
        let scale = match &mut self.state.borrow_mut().scene {
            Scene::Turning(_) => scale.max(f32::EPSILON),
            Scene::Blowing(weather) => {
                weather.fit((clip.w / 2., clip.h / 2.));
                1.
            }
        };
        let place = move |position: Point<Pixels>| {
            let from = position - gap.center();
            (f32::from(from.x) / scale, f32::from(from.y) / scale)
        };
        let down = self.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            let taken = gap.contains(&event.position) && !covered(cx);
            down.state
                .borrow_mut()
                .press(taken.then(|| (event.position, place(event.position))));
        });
        let drag = self.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            // A button let go where the window could not see it ends the drag here.
            let held = event.pressed_button == Some(MouseButton::Left);
            let at = place(event.position);
            let mut state = drag.state.borrow_mut();
            let felt = if held {
                state.drag(event.position, at, drag.reduced)
            } else {
                state.release(None, drag.reduced)
            };
            drop(state);
            if felt && drag.reduced {
                (drag.moved)(cx);
            }
        });
        let up = self.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            let at = place(event.position);
            let felt = {
                let mut state = up.state.borrow_mut();
                state.drag(event.position, at, up.reduced);
                state.release(Some(at), up.reduced)
            };
            if felt && up.reduced {
                (up.moved)(cx);
            }
        });
    }
}

impl State {
    fn at_rest(&self) -> bool {
        self.hold.is_none()
            && match &self.scene {
                Scene::Turning(body) => body.at_rest(),
                Scene::Blowing(weather) => weather.at_rest(),
            }
    }

    /// A press at a window position and its place in the scene, or one that landed
    /// anywhere else.
    fn press(&mut self, landed: Option<(Point<Pixels>, (f32, f32))>) {
        self.strayed = 0.;
        self.press = landed.map(|(position, _)| position);
        self.hold = landed.map(|(_, at)| Hold {
            from: at,
            felt: at,
            at,
            leaving: false,
        });
        self.played =
            landed.is_some() && matches!(&self.scene, Scene::Turning(body) if body.is_turning());
    }

    /// Whether the scene has a hand on it to follow to `at`.
    fn drag(&mut self, position: Point<Pixels>, at: (f32, f32), reduced: bool) -> bool {
        let (Some(press), Some(hold)) = (self.press, &mut self.hold) else {
            return false;
        };
        let far = position - press;
        self.strayed = self.strayed.max(f32::from(far.x).hypot(f32::from(far.y)));
        self.played |= self.strayed > SLOP;
        hold.at = at;
        if reduced && let Scene::Turning(body) = &mut self.scene {
            body.follow((at.0 - hold.felt.0, at.1 - hold.felt.1));
            hold.felt = at;
        }
        true
    }

    /// Whether there was a hand to let go. A throw's last movement is still felt,
    /// however soon the next frame comes.
    fn release(&mut self, at: Option<(f32, f32)>, reduced: bool) -> bool {
        self.press = None;
        let Some(hold) = &mut self.hold else {
            return false;
        };
        if reduced {
            self.hold = None;
            if let Scene::Turning(body) = &mut self.scene {
                body.settle();
            }
            return true;
        }
        hold.at = at.unwrap_or(hold.at);
        hold.leaving = true;
        true
    }

    fn advance(&mut self, now: Instant, reduced: bool) {
        let since = self.clock.replace(now);
        if reduced || self.at_rest() {
            self.owed = 0.;
            return;
        }
        let passed = since.map_or(Duration::ZERO, |since| now.saturating_duration_since(since));
        self.owed += passed.min(CATCH_UP).as_secs_f32();
        let steps = (self.owed / STEP) as usize;
        self.owed -= steps as f32 * STEP;
        for left in (1..=steps).rev() {
            // The hand goes evenly from where the last frame left it to where it
            // is now, so its speed does not depend on when the events came.
            let hand = self.hold.as_mut().map(|hold| {
                let share = 1. / left as f32;
                let moved = (
                    (hold.at.0 - hold.felt.0) * share,
                    (hold.at.1 - hold.felt.1) * share,
                );
                hold.felt = (hold.felt.0 + moved.0, hold.felt.1 + moved.1);
                Hand {
                    from: hold.from,
                    at: hold.felt,
                    moved,
                }
            });
            match &mut self.scene {
                Scene::Turning(body) => body.step(STEP, hand),
                Scene::Blowing(weather) => weather.step(STEP, hand),
            }
        }
        if steps > 0 && self.hold.is_some_and(|hold| hold.leaving) {
            self.hold = None;
        }
    }
}

#[cfg(test)]
mod tests;
