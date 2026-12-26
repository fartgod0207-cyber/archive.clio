use std::cell::RefCell;
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Element, HtmlElement, KeyboardEvent, PointerEvent};

const W: i32 = 24;
const H: i32 = 14;

struct Game {
    body: Vec<(i32, i32)>, // head first
    dir: (i32, i32),
    next: (i32, i32),
    food: (i32, i32),
    seed: u32,
    over: bool,
    screen: Element,
    timer: i32,
}

thread_local! {
    static GAME: RefCell<Option<Game>> = RefCell::new(None);
    static LISTENING: RefCell<bool> = RefCell::new(false);
    static TOUCH: RefCell<Option<(i32, i32)>> = RefCell::new(None);
}

impl Game {
    fn place_food(&mut self) {
        let free: Vec<(i32, i32)> = (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .filter(|p| !self.body.contains(p))
            .collect();
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        match free.get((self.seed >> 16) as usize % free.len().max(1)) {
            Some(&spot) => self.food = spot,
            None => self.over = true, // board is full
        }
    }

    fn step(&mut self) {
        self.dir = self.next;
        // rem_euclid wraps around: leaving one side brings you in on the other
        let head = (
            (self.body[0].0 + self.dir.0).rem_euclid(W),
            (self.body[0].1 + self.dir.1).rem_euclid(H),
        );
        let eats = head == self.food;
        if !eats {
            self.body.pop();
        }
        if head.0 < 0 || head.0 >= W || head.1 < 0 || head.1 >= H || self.body.contains(&head) {
            self.over = true;
            return;
        }
        self.body.insert(0, head);
        if eats {
            self.place_food();
        }
    }

    fn draw(&self) {
        let edge = format!("+{}+\n", "-".repeat(W as usize));
        let mut out = edge.clone();
        for y in 0..H {
            out.push('|');
            for x in 0..W {
                out.push(match (x, y) {
                    p if p == self.body[0] => '@',
                    p if self.body.contains(&p) => 'o',
                    p if p == self.food => '*',
                    _ => ' ',
                });
            }
            out.push_str("|\n");
        }
        out.push_str(&edge);
        out.push_str(&format!("score: {}\n", self.body.len() - 3));
        out.push_str(if self.over {
            "GAME OVER. tap or r = again"
        } else {
            "swipe or arrows to move"
        });
        self.screen.set_text_content(Some(&out));
    }
}

fn new_game(screen: Element, timer: i32, seed: u32) -> Game {
    let mut game = Game {
        body: vec![(5, 7), (4, 7), (3, 7)],
        dir: (1, 0),
        next: (1, 0),
        food: (15, 7),
        seed,
        over: false,
        screen,
        timer,
    };
    game.place_food();
    game
}

pub fn running() -> bool {
    GAME.with(|g| g.borrow().is_some())
}

fn stop() {
    if let Some(game) = GAME.with(|g| g.borrow_mut().take()) {
        web_sys::window().unwrap().clear_interval_with_handle(game.timer);
        game.screen.set_class_name("game"); // lets the page scroll again
    }
}

fn tick() {
    let gone = GAME.with(|g| {
        let mut slot = g.borrow_mut();
        let Some(game) = slot.as_mut() else { return false };
        if !game.screen.is_connected() {
            return true; // the screen was cleared
        }
        if !game.over {
            game.step();
            game.draw();
        }
        false
    });
    if gone {
        stop();
    }
}

fn key(e: KeyboardEvent) {
    if e.ctrl_key() || e.meta_key() || GAME.with(|g| g.borrow().is_none()) {
        return;
    }
    // while playing, keys go to the game and not the prompt
    e.prevent_default();
    e.stop_propagation();
    let k = e.key().to_lowercase();
    if k == "q" || k == "escape" {
        stop();
        focus_prompt();
        return;
    }
    match k.as_str() {
        "r" => restart(e.time_stamp()),
        "arrowup" | "w" => turn((0, -1), e.time_stamp()),
        "arrowdown" | "s" => turn((0, 1), e.time_stamp()),
        "arrowleft" | "a" => turn((-1, 0), e.time_stamp()),
        "arrowright" | "d" => turn((1, 0), e.time_stamp()),
        _ => {}
    }
}

fn focus_prompt() {
    let document = web_sys::window().unwrap().document().unwrap();
    if let Some(input) = document.get_element_by_id("input") {
        let _ = input.unchecked_into::<HtmlElement>().focus();
    }
}

fn turn(dir: (i32, i32), time: f64) {
    GAME.with(|g| {
        let mut slot = g.borrow_mut();
        let Some(game) = slot.as_mut() else { return };
        game.seed ^= time as u32;
        // no turning straight back into yourself
        if (dir.0 + game.dir.0, dir.1 + game.dir.1) != (0, 0) {
            game.next = dir;
        }
    });
}

fn restart(time: f64) {
    GAME.with(|g| {
        let mut slot = g.borrow_mut();
        let Some(game) = slot.as_mut() else { return };
        if game.over {
            *game = new_game(game.screen.clone(), game.timer, game.seed ^ time as u32);
            game.draw();
        }
    });
}

/// Swipes turn the snake; a tap on the board restarts after game over.
fn pointer(e: PointerEvent) {
    if !running() {
        return;
    }
    let here = (e.client_x(), e.client_y());
    match e.type_().as_str() {
        "pointerdown" => TOUCH.with(|t| *t.borrow_mut() = Some(here)),
        "pointermove" => {
            let Some(from) = TOUCH.with(|t| *t.borrow()) else { return };
            let (dx, dy) = (here.0 - from.0, here.1 - from.1);
            if dx.abs().max(dy.abs()) < 24 {
                return;
            }
            let dir = if dx.abs() > dy.abs() { (dx.signum(), 0) } else { (0, dy.signum()) };
            turn(dir, e.time_stamp());
            // measure the next turn from here, so one long drag can turn twice
            TOUCH.with(|t| *t.borrow_mut() = Some(here));
        }
        kind => {
            TOUCH.with(|t| *t.borrow_mut() = None);
            let on_board = e
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .is_some_and(|el| el.class_list().contains("game"));
            if kind == "pointerup" && on_board {
                restart(e.time_stamp());
            }
        }
    }
}

/// Start a game, drawing into `screen`.
pub fn start(screen: Element) {
    stop();
    let window = web_sys::window().unwrap();

    if !LISTENING.with(|l| l.replace(true)) {
        let on_key = Closure::<dyn FnMut(KeyboardEvent)>::new(key);
        window
            .document()
            .unwrap()
            .add_event_listener_with_callback_and_bool("keydown", on_key.as_ref().unchecked_ref(), true)
            .unwrap();
        on_key.forget();

        let on_pointer = Closure::<dyn FnMut(PointerEvent)>::new(pointer);
        let document = window.document().unwrap();
        for kind in ["pointerdown", "pointermove", "pointerup", "pointercancel"] {
            document
                .add_event_listener_with_callback(kind, on_pointer.as_ref().unchecked_ref())
                .unwrap();
        }
        on_pointer.forget();
    }

    // close the phone keyboard so the board is visible
    if let Some(active) = window.document().unwrap().active_element() {
        let _ = active.unchecked_into::<HtmlElement>().blur();
    }

    let on_tick = Closure::<dyn FnMut()>::new(tick);
    let timer = window
        .set_interval_with_callback_and_timeout_and_arguments_0(on_tick.as_ref().unchecked_ref(), 140)
        .unwrap();
    on_tick.forget();

    let game = new_game(screen, timer, timer as u32);
    game.draw();
    GAME.with(|g| *g.borrow_mut() = Some(game));
}
