use gpui::{AppContext as _, Application, WindowOptions};
use std::process;

fn main() {
    let platform = gpui_platform::current_platform(false);
    let application = if std::env::var("MEMEX_EXPERIMENTAL_A11Y").as_deref() == Ok("1") {
        Application::with_platform(platform)
    } else {
        Application::new_inaccessible(platform)
    };

    application.run(|cx| {
        let open_window = cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| gpui::Empty));
        cx.spawn(async move |cx| {
            if let Err(e) = open_window.await {
                cx.update(|_| {
                    eprintln!("memex failed to open a window: {e:?}");
                    process::exit(1);
                });
            }
        })
        .detach();
    })
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    #[gpui::test]
    fn test_open_empty_window(cx: &mut TestAppContext) {
        cx.add_empty_window();
        assert_eq!(cx.windows().len(), 1);
    }
}
