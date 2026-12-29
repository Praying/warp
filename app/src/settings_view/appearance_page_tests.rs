use pathfinder_geometry::vector::vec2f;
use warpui::platform::WindowStyle;
use warpui::{App, Presenter, WindowInvalidation};

use super::{AppearanceSettingsPageView, TerminalFallbackFontWidget};
use crate::gpu_state::GPUState;
use crate::i18n::{AppLanguage, set_language};
use crate::settings_view::settings_page::{FilteredPageType, SettingsWidget};
use crate::test_util::terminal::initialize_app_for_terminal_view;

fn visible_widgets(view: &AppearanceSettingsPageView) -> Vec<&'static str> {
    let FilteredPageType::Categorized { categories, .. } = view.page.get_filtered() else {
        panic!("expected categorized appearance settings");
    };
    categories
        .into_iter()
        .flat_map(|category| category.widgets)
        .map(|widget| widget.widget_id())
        .collect()
}

#[test]
#[serial_test::serial(language)]
fn fallback_font_search_works_in_chinese_and_english() {
    App::test((), |mut app| async move {
        initialize_app_for_terminal_view(&mut app);
        app.add_singleton_model(|_| GPUState::new());
        let (window_id, view) =
            app.add_window(WindowStyle::NotStealFocus, AppearanceSettingsPageView::new);
        let all_widgets = view.read(&app, |view, _| visible_widgets(view));
        let fallback = TerminalFallbackFontWidget::static_widget_id();
        let render = |app: &mut App| {
            app.update(|ctx| {
                let mut presenter = Presenter::new(window_id);
                presenter.invalidate(
                    WindowInvalidation {
                        updated: [view.id()].into_iter().collect(),
                        ..Default::default()
                    },
                    ctx,
                );
                presenter.build_scene(vec2f(900., 900.), 1., None, ctx);
            });
        };

        set_language(AppLanguage::SimplifiedChinese);
        view.update(&mut app, |view, ctx| {
            view.page.update_filter("回退字体", ctx);
            assert_eq!(visible_widgets(view), [fallback]);
        });
        render(&mut app);

        set_language(AppLanguage::English);
        view.update(&mut app, |view, ctx| {
            view.page.update_filter("fallback font", ctx);
            assert_eq!(visible_widgets(view), [fallback]);
            view.page.update_filter("unrelated-query", ctx);
            assert!(visible_widgets(view).is_empty());
            view.page.update_filter("", ctx);
            assert_eq!(visible_widgets(view), all_widgets);
        });
        render(&mut app);
    });
}
