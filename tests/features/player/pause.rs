use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::prelude::*;
use terminal::app::build_test_app;
use terminal::maps::{Map, MapBuilder};
use terminal::state::GameState;
use terminal::ui::setup_pause_menu;

fn create_test_app() -> App {
    let mut app = build_test_app(pause_map());
    app.add_systems(OnEnter(GameState::Paused), setup_pause_menu);
    app
}

fn pause_map() -> Map {
    let floor_size = Vec3::new(60.0, 0.1, 60.0);
    MapBuilder::new("pause").with_floor(floor_size).build()
}

fn get_current_state(app: &App) -> GameState {
    app.world().resource::<State<GameState>>().get().clone()
}

fn send_key(app: &mut App, key_code: KeyCode, state: ButtonState) {
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
}

fn press_escape(app: &mut App) {
    send_key(app, KeyCode::Escape, ButtonState::Pressed);
    app.update();
    send_key(app, KeyCode::Escape, ButtonState::Released);
    app.update();
}

fn pause_menu_is_visible(app: &mut App) -> bool {
    app.world_mut()
        .query::<&Text>()
        .iter(app.world())
        .any(|text| text.0 == "Press Esc to continue")
}

#[test]
fn pressing_escape_pauses_game() {
    let mut app = create_test_app();
    assert_eq!(get_current_state(&app), GameState::Playing);

    press_escape(&mut app);

    assert_eq!(get_current_state(&app), GameState::Paused);
    assert!(pause_menu_is_visible(&mut app), "pause menu should appear");
}

#[test]
fn pressing_escape_resumes_game() {
    let mut app = create_test_app();
    press_escape(&mut app);
    assert_eq!(get_current_state(&app), GameState::Paused);
    assert!(pause_menu_is_visible(&mut app), "pause menu should appear");

    press_escape(&mut app);

    assert_eq!(get_current_state(&app), GameState::Playing);
    assert!(!pause_menu_is_visible(&mut app), "pause menu should be removed");
}
