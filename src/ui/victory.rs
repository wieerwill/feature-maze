use super::{
    hud::{format_elapsed_time, format_total},
    menu,
    widgets::*,
};
use crate::{
    input::{MenuCommand, NAME_BACKSPACE, NAME_KEY_COLUMNS, NAME_KEYS, RunReadiness},
    leaderboard::{MAX_NAME, SaveError, ScoreStatus, Victory, load_scores},
    level_timer::RunTimer,
    state::GameState,
};
use bevy::prelude::*;

#[derive(Component)]
struct VictoryMenu;

#[derive(Component)]
enum VictoryText {
    Team,
    Count,
    Notice,
    Controls,
    CurrentRow,
}

#[derive(Component)]
struct Editor;

const SCORE_ROW_WIDTH: f32 = 490.;

/// Builds the menu from loaded scores and applies edits before Bevy lays out the UI.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(GameState::Complete),
        spawn_victory_menu.after(load_scores),
    )
    .add_systems(
        PostUpdate,
        (scale_menu, update_victory_menu, update_buttons)
            .before(bevy::ui::UiSystems::Prepare)
            .run_if(in_state(GameState::Complete)),
    )
    .add_systems(OnExit(GameState::Complete), reset_menu_scale);
}

/// Keeps replay and lobby actions available even when the team cannot submit a score.
fn spawn_victory_menu(mut commands: Commands, run: Res<RunTimer>, victory: Res<Victory>) {
    commands
        .spawn((
            VictoryMenu,
            menu::overlay("Victory menu", GameState::Complete),
        ))
        .with_children(|root| {
            root.spawn((
                column(2.),
                children![
                    (label("VICTORY!", 54., GOLD), TextShadow::default()),
                    label("You escaped together!", 23., IVORY),
                ],
            ));
            root.spawn(panel()).with_children(|card| {
                card.spawn(row(34.)).with_children(|body| {
                    body.spawn(column(14.))
                        .with_children(|board| spawn_leaderboard(board, &run, &victory));
                    let show_editor = victory.has_pending_score();
                    if show_editor {
                        body.spawn((Editor, column(10.)))
                            .with_children(spawn_team_name_editor);
                    }
                });
                card.spawn(row(14.)).with_children(|actions| {
                    menu::spawn_actions(actions, button, "PLAY AGAIN");
                });
                card.spawn((VictoryText::Controls, label("", 16., SAGE)));
            });
        });
}

/// Shows the top three and adds the team's row separately only if it falls below third.
fn spawn_leaderboard(board: &mut ChildSpawnerCommands, run: &RunTimer, victory: &Victory) {
    const TOP_RANKS: usize = 3;

    board.spawn(label(&format_total(run.elapsed.as_secs()), 32., GOLD));
    board.spawn(label("LEADERBOARD", 21., IVORY));
    let show_empty_board = victory.scores.is_empty() && victory.status == ScoreStatus::Ready;
    if show_empty_board {
        board.spawn(label("No saved times yet", 19., SAGE));
    }
    for index in 0..victory.scores.len().min(TOP_RANKS) {
        spawn_score_row(board, victory, index);
    }
    if let Some(index) = victory.current.filter(|&index| index >= TOP_RANKS) {
        board.spawn((
            Node {
                width: px(SCORE_ROW_WIDTH),
                height: px(1),
                ..default()
            },
            BackgroundColor(SAGE),
        ));
        spawn_score_row(board, victory, index);
    }
    let show_unranked_notice = !run.ranked;
    if show_unranked_notice {
        board.spawn(label(
            "Unranked   /   Start at Level 1 to compete",
            17.,
            SAGE,
        ));
    }
    board.spawn((VictoryText::Notice, label("", 17., GOLD)));
}

/// Uses the full standings index for rank and marks the current name for live edits.
fn spawn_score_row(board: &mut ChildSpawnerCommands, victory: &Victory, index: usize) {
    let current = victory.current == Some(index);
    let color = if current { GOLD } else { IVORY };
    let score = &victory.scores[index];
    board
        .spawn(Node {
            width: px(SCORE_ROW_WIDTH),
            justify_content: JustifyContent::SpaceBetween,
            ..row(8.)
        })
        .with_children(|line| {
            line.spawn((
                Node {
                    width: px(58),
                    ..default()
                },
                children![label(&format!("#{}", index + 1), 19., color)],
            ));
            line.spawn(Node {
                flex_grow: 1.,
                ..default()
            })
            .with_children(|cell| {
                let mut team = cell.spawn(label(&score.name, 19., color));
                if current {
                    team.insert(VictoryText::CurrentRow);
                }
            });
            let time = format_elapsed_time(score.seconds);
            line.spawn(label(&time, 19., color));
        });
}

/// Shares key indices with gamepad navigation so clicks and South select the same characters.
fn spawn_team_name_editor(editor: &mut ChildSpawnerCommands) {
    editor.spawn((
        row(18.),
        children![
            label("TEAM NAME", 20., GOLD),
            (VictoryText::Count, label("", 16., SAGE))
        ],
    ));
    editor.spawn((
        button_frame(MenuCommand::EditName, 456., 42.),
        children![(VictoryText::Team, label("", 20., IVORY))],
    ));
    for (row_index, keys) in NAME_KEYS.chunks(NAME_KEY_COLUMNS).enumerate() {
        editor.spawn(row(4.)).with_children(|line| {
            for (column_index, &key) in keys.iter().enumerate() {
                let text = match key {
                    b' ' => "SP".into(),
                    NAME_BACKSPACE => "Del".into(),
                    _ => char::from(key).to_string(),
                };
                let index = row_index * NAME_KEY_COLUMNS + column_index;
                line.spawn((
                    button_frame(MenuCommand::NameKey(index), 42., 35.),
                    children![label(&text, 17., IVORY)],
                ));
            }
        });
    }
    editor.spawn(label("D-pad to move   /   A to type", 15., SAGE));
    editor.spawn(button(
        MenuCommand::SaveScore,
        "SAVE SCORE",
        "Enter  /  Start",
    ));
}

/// Prompts for the first record only when the preview is the board's sole entry.
fn score_notice(victory: &Victory) -> &'static str {
    let first_record_pending = victory.has_pending_score() && victory.scores.len() == 1;
    match victory.status {
        ScoreStatus::Ready if first_record_pending => "Name your team to set the first record!",
        ScoreStatus::Ready => "",
        ScoreStatus::Unavailable => "Local scores unavailable. Saving disabled.",
        ScoreStatus::Unreadable => "Unreadable scores. Saving disabled.",
        ScoreStatus::NameRequired => "Enter a team name first",
        ScoreStatus::SaveFailed(SaveError::Changed) => {
            "Scores changed elsewhere. This score could not be saved."
        }
        ScoreStatus::SaveFailed(SaveError::Unavailable) => "Could not save locally. Try again.",
        ScoreStatus::Saved => "Score saved",
    }
}

fn update_buttons(victory: Res<Victory>, readiness: Res<RunReadiness>, mut buttons: MenuButtons) {
    buttons.update(|command| match command {
        MenuCommand::NameKey(i) if i == victory.selected_key => ButtonStyle::SelectedKey,
        MenuCommand::EditName if victory.name_focused => ButtonStyle::Focused,
        MenuCommand::SaveScore if victory.team_name().trim().is_empty() => ButtonStyle::Disabled,
        MenuCommand::SaveScore => ButtonStyle::Active,
        _ => menu::action_style(command, *readiness == RunReadiness::Ready),
    });
}

/// Refreshes the preview and control hints without rebuilding the standings.
/// A successful save hides the editor and leaves the team's rank visible.
fn update_victory_menu(
    victory: Res<Victory>,
    status: Res<RunReadiness>,
    mut labels: Query<(&VictoryText, &mut Text)>,
    mut editor: Query<&mut Node, With<Editor>>,
) {
    let menu_needs_update = victory.is_changed() || status.is_changed();
    if !menu_needs_update {
        return;
    }
    let score_saved = victory.status == ScoreStatus::Saved;
    if score_saved {
        for mut node in &mut editor {
            node.display = Display::None;
        }
    }
    let editor_hint = if victory.name_focused {
        "Press Esc to leave the name field and use keyboard shortcuts."
    } else if victory.has_pending_score() {
        "Press Enter to edit your team name."
    } else {
        ""
    };
    for (kind, mut text) in &mut labels {
        let value = match kind {
            VictoryText::Team => {
                let show_placeholder = victory.team_name().is_empty();
                if show_placeholder {
                    "Enter your team name".into()
                } else if victory.name_focused {
                    format!("{}_", victory.team_name())
                } else {
                    victory.team_name().into()
                }
            }
            VictoryText::Count => format!("{}/{}", victory.team_name().len(), MAX_NAME),
            VictoryText::Notice => score_notice(&victory).into(),
            VictoryText::CurrentRow => match victory.team_name().trim() {
                "" => "Your Team".into(),
                team => team.into(),
            },
            VictoryText::Controls => menu::readiness_hint(
                &status,
                "Release player controls to play again.",
                editor_hint,
            )
            .into(),
        };
        text.set_if_neq(Text::new(value));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{state::app::StatesPlugin, window::PrimaryWindow};
    use std::time::Duration;

    /// Opens the menu with supplied scores so UI tests never read the player's leaderboard.
    fn victory_menu_app(ranked: bool, data: &str) -> App {
        let run = RunTimer {
            ranked,
            elapsed: Duration::from_secs(75),
        };
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_state::<GameState>()
            .init_resource::<UiScale>()
            .init_resource::<Time<Real>>()
            .init_resource::<RunReadiness>()
            .insert_resource(Victory::new(&run, data))
            .insert_resource(run)
            .add_plugins(plugin);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app.update();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Complete);
        app.update();
        app.update();
        app
    }

    #[test]
    fn rejoin_hint_takes_priority_over_name_entry_until_ready() {
        let mut app = victory_menu_app(true, "");
        let mut labels = app.world_mut().query::<(&VictoryText, &Text)>();
        for (readiness, hint) in [
            (
                RunReadiness::WaitingForGamepad,
                "Gamepad lost. Press A to rejoin.",
            ),
            (
                RunReadiness::ReleaseControls,
                "Release player controls to play again.",
            ),
            (
                RunReadiness::Ready,
                "Press Esc to leave the name field and use keyboard shortcuts.",
            ),
        ] {
            app.insert_resource(readiness);
            app.update();
            assert!(
                labels
                    .iter(app.world())
                    .any(|(kind, text)| matches!(kind, VictoryText::Controls) && text.0 == hint)
            );
        }
    }

    #[test]
    fn first_finish_previews_the_team_name_and_saves_without_empty_rows() {
        let mut app = victory_menu_app(true, "");
        let mut texts = app.world_mut().query::<&Text>();
        let mut has = |app: &App, value: &str| texts.iter(app.world()).any(|t| t.0 == value);
        assert!(has(&app, "Enter your team name"));
        assert!(has(&app, "#1"));
        assert!(!has(&app, "#2"));
        assert!(app.world().resource::<Victory>().name_focused);
        app.world_mut()
            .resource_mut::<Victory>()
            .append_name_chars("The Forest Duo".chars());
        app.update();
        assert!(has(&app, "The Forest Duo"));
        assert!(has(&app, "14/20"));
        app.world_mut()
            .resource_mut::<Victory>()
            .save_score_with(|_, _| Ok(()));
        app.update();
        assert!(has(&app, "Score saved"));
        assert!(!has(&app, "Name your team to set the first record!"));
        let mut editor = app.world_mut().query_filtered::<&Node, With<Editor>>();
        assert_eq!(editor.single(app.world()).unwrap().display, Display::None);
    }

    #[test]
    fn unranked_first_finish_has_no_fake_ranks_or_editor() {
        let mut app = victory_menu_app(false, "");
        let mut texts = app.world_mut().query::<&Text>();
        assert!(texts.iter(app.world()).any(|t| t.0 == "No saved times yet"));
        assert!(
            !texts
                .iter(app.world())
                .any(|t| t.0.starts_with('#') || t.0 == "SAVE SCORE")
        );
    }

    #[test]
    fn victory_shows_top_three_and_personal_rank_once_then_cleans_up() {
        let mut app = victory_menu_app(
            true,
            "feature-maze-v1\n10\tOne\n20\tTwo\n30\tThree\n40\tFour",
        );
        let mut menus = app.world_mut().query::<&VictoryMenu>();
        assert_eq!(menus.iter(app.world()).count(), 1);
        let mut texts = app.world_mut().query::<&Text>();
        let visible: Vec<_> = texts.iter(app.world()).map(|t| t.0.as_str()).collect();
        for text in [
            "TOTAL 1:15",
            "One",
            "Two",
            "Three",
            "#5",
            "Your Team",
            "0/20",
        ] {
            assert!(visible.contains(&text), "{text}");
        }
        assert!(!visible.contains(&"Four"));
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Lobby);
        app.update();
        assert!(menus.iter(app.world()).next().is_none());
        assert!(texts.iter(app.world()).next().is_none());
    }
}
