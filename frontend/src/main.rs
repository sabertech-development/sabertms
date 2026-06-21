#![allow(dead_code)]

mod app;
mod browser_time;
mod features;
mod nav;
mod page_frame;
mod pages;
mod shared_shell;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount_to_body(app::App);
}
