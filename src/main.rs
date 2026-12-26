mod pages;
mod snake;

use pages::PAGES;
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Document, Element, HtmlElement, HtmlInputElement, KeyboardEvent, MouseEvent};

const BANNER: &str = r" ██████╗██╗     ██╗ ██████╗ 
██╔════╝██║     ██║██╔═══██╗
██║     ██║     ██║██║   ██║
██║     ██║     ██║██║   ██║
╚██████╗███████╗██║╚██████╔╝
 ╚═════╝╚══════╝╚═╝ ╚═════╝";

fn document() -> Document {
    web_sys::window().unwrap().document().unwrap()
}

fn by_id(id: &str) -> Element {
    document().get_element_by_id(id).unwrap()
}

/// Append one element to the screen. Text is never parsed as HTML.
fn print(tag: &str, class: &str, text: &str) -> Element {
    let el = document().create_element(tag).unwrap();
    el.set_class_name(class);
    el.set_text_content(Some(text));
    by_id("output").append_child(&el).unwrap();
    el
}

fn line(class: &str, text: &str) {
    print("div", class, text);
}

fn home() {
    by_id("output").set_inner_html("");
    print("pre", "banner", BANNER);
    print("div", "heading", "[ PAGES ]");
    for (i, (title, _)) in PAGES.iter().enumerate() {
        let n = (i + 1).to_string();
        let item = print("button", "item", &format!("[{n}] {title}"));
        item.set_attribute("data-cmd", &n).unwrap();
    }
    // Snake takes the number after the last page
    let game = print("button", "item", &format!("[{}] SNAKE", PAGES.len() + 1));
    game.set_attribute("data-cmd", "snake").unwrap();
    line("dim", "type a number, or 'help'");
}

fn play_snake() {
    snake::start(print("pre", "game live", ""));
    print("button", "item", "[ QUIT ]").set_attribute("data-cmd", "home").unwrap();
}

fn run(input: &str) {
    let cmd = input.trim().to_lowercase();
    match cmd.as_str() {
        "" => {}
        "home" | "back" | "ls" | "clear" => home(),
        "snake" => play_snake(),
        c if c == (PAGES.len() + 1).to_string() => play_snake(),
        "help" => {
            line("echo", "> help");
            line("text", "1, 2, ...   open a page");
            line("text", "home        return to the menu");
            line("text", "help        show this list");
        }
        _ => {
            line("echo", &format!("> {cmd}"));
            let page = cmd
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .and_then(|i| PAGES.get(i));
            match page {
                Some((title, body)) => {
                    line("heading", &format!("[ {title} ]"));
                    line("text", body.trim_end());
                    line("dim", "type 'home' to go back");
                }
                None => line("text", &format!("unknown command: {cmd}")),
            }
        }
    }
    by_id("prompt").scroll_into_view_with_bool(false);
}

fn main() {
    let input: HtmlInputElement = by_id("input").unchecked_into();

    let field = input.clone();
    let mut history: Vec<String> = Vec::new();
    let mut cursor = 0;
    let on_key = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
        match e.key().as_str() {
            "Enter" => {
                let value = field.value();
                field.set_value("");
                if !value.trim().is_empty() {
                    history.push(value.clone());
                }
                cursor = history.len();
                run(&value);
            }
            "ArrowUp" if cursor > 0 => {
                e.prevent_default();
                cursor -= 1;
                field.set_value(&history[cursor]);
            }
            "ArrowDown" if cursor < history.len() => {
                e.prevent_default();
                cursor += 1;
                field.set_value(history.get(cursor).map_or("", String::as_str));
            }
            _ => {}
        }
    });
    input
        .add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref())
        .unwrap();
    on_key.forget();

    // Clicking a menu item runs it; clicking anywhere keeps the prompt focused.
    let field = input.clone();
    let on_click = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
        let target = e.target().and_then(|t| t.dyn_into::<HtmlElement>().ok());
        if let Some(cmd) = target.and_then(|t| t.get_attribute("data-cmd")) {
            run(&cmd);
        }
        if !snake::running() {
            let _ = field.focus();
        }
    });
    document()
        .add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())
        .unwrap();
    on_click.forget();

    home();
    let _ = input.focus();
}
