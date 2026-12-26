use crate::{level_timer::RunTimer, state::GameState};
use bevy::prelude::*;
use std::fmt::Write;

pub(crate) const MAX_NAME: usize = 20;
const HEADER: &str = "feature-maze-v1";

/// Keeps the score preview alive only while the victory menu is open.
pub(crate) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Complete), load_scores)
        .add_systems(OnExit(GameState::Complete), |mut commands: Commands| {
            commands.remove_resource::<Victory>();
        });
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ScoreStatus {
    #[default]
    Ready,
    Unavailable,
    Unreadable,
    NameRequired,
    SaveFailed(SaveError),
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SaveError {
    Changed,
    Unavailable,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Score {
    pub name: String,
    pub seconds: u64,
}

#[derive(Resource, Default)]
pub(crate) struct Victory {
    pub scores: Vec<Score>,
    pub current: Option<usize>,
    pub name_focused: bool,
    pub selected_key: usize,
    pub status: ScoreStatus,
    loaded_data: String,
}

/// Loads the board before the menu opens. A read failure disables saving for this finish.
pub(crate) fn load_scores(mut commands: Commands, run: Res<RunTimer>) {
    commands.insert_resource(match storage::read_snapshot() {
        Ok(data) => Victory::new(&run, data),
        Err(()) => Victory {
            status: ScoreStatus::Unavailable,
            ..default()
        },
    });
}

/// Restricts names to ASCII so the byte limit matches the displayed character count.
fn is_allowed_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '\'')
}

/// Accepts an empty store but rejects the entire board if the header or any row is invalid.
fn parse_scores(data: &str) -> Option<Vec<Score>> {
    let no_scores_stored = data.is_empty();
    if no_scores_stored {
        return Some(Vec::new());
    }
    let mut lines = data.lines();
    let unsupported_format = lines.next()? != HEADER;
    if unsupported_format {
        return None;
    }
    lines
        .map(|line| {
            let (seconds, name) = line.split_once('\t')?;
            let invalid_team_name = name.trim().is_empty()
                || name.len() > MAX_NAME
                || !name.chars().all(is_allowed_name_char);
            if invalid_team_name {
                return None;
            }
            Some(Score {
                name: name.trim().into(),
                seconds: seconds.parse().ok()?,
            })
        })
        .collect()
}

impl Victory {
    /// Previews a ranked run after all earlier submissions with the same whole-second time.
    /// Unranked runs leave the saved standings intact.
    pub fn new(run: &RunTimer, data: impl Into<String>) -> Self {
        let loaded_data = data.into();
        // Never replace an unreadable leaderboard with a single new result.
        let Some(mut scores) = parse_scores(&loaded_data) else {
            return Self {
                status: ScoreStatus::Unreadable,
                ..default()
            };
        };
        scores.sort_by_key(|score| score.seconds);
        let current = run.ranked.then(|| {
            let seconds = run.elapsed.as_secs();
            let index = scores.partition_point(|score| score.seconds <= seconds);
            scores.insert(
                index,
                Score {
                    name: String::new(),
                    seconds,
                },
            );
            index
        });
        Self {
            scores,
            current,
            name_focused: run.ranked,
            loaded_data,
            ..default()
        }
    }

    /// A saved row stays highlighted through `current` but can no longer be edited.
    fn pending_score_index(&self) -> Option<usize> {
        self.current.filter(|_| self.status != ScoreStatus::Saved)
    }

    /// Returns whether the team can still edit and submit this run, including after a failed save.
    pub fn has_pending_score(&self) -> bool {
        self.pending_score_index().is_some()
    }

    /// Returns the untrimmed field contents, or an empty string when the run has no row.
    pub fn team_name(&self) -> &str {
        self.current.map_or("", |index| &self.scores[index].name)
    }

    /// Appends valid characters to the preview until the name reaches [`MAX_NAME`].
    pub fn append_name_chars(&mut self, chars: impl IntoIterator<Item = char>) {
        let Some(index) = self.pending_score_index() else {
            return;
        };
        let name = &mut self.scores[index].name;
        let remaining = MAX_NAME - name.len();
        name.extend(
            chars
                .into_iter()
                .filter(|&c| is_allowed_name_char(c))
                .take(remaining),
        );
        let name_requirement_met =
            self.status == ScoreStatus::NameRequired && !name.trim().is_empty();
        if name_requirement_met {
            self.status = ScoreStatus::Ready;
        }
    }

    /// Removes the last character only while the score is editable.
    pub fn backspace(&mut self) {
        if let Some(index) = self.pending_score_index() {
            self.scores[index].name.pop();
        }
    }

    /// Attempts a local save and exposes the outcome to the menu through [`ScoreStatus`].
    pub fn save_score(&mut self) {
        self.save_score_with(storage::write_if_unchanged);
    }

    /// Passes the original snapshot and the complete replacement board to `write`.
    /// A blank name skips the write. Only a successful write closes the editor.
    pub(crate) fn save_score_with(
        &mut self,
        write: impl FnOnce(&str, &str) -> Result<(), SaveError>,
    ) {
        let has_pending_score = self.has_pending_score();
        if !has_pending_score {
            return;
        }
        let team_name_missing = self.team_name().trim().is_empty();
        if team_name_missing {
            self.status = ScoreStatus::NameRequired;
            return;
        }
        let mut data = format!("{HEADER}\n");
        for score in &self.scores {
            writeln!(data, "{}\t{}", score.seconds, score.name.trim()).unwrap();
        }
        self.status = match write(&self.loaded_data, &data) {
            Ok(()) => {
                self.name_focused = false;
                ScoreStatus::Saved
            }
            Err(error) => ScoreStatus::SaveFailed(error),
        };
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use super::SaveError;
    use std::{
        env, fs,
        io::ErrorKind,
        path::{Path, PathBuf},
    };

    /// Resolves the per-user score file without creating directories on a read.
    fn score_file_path() -> Result<PathBuf, ()> {
        let root = env::var_os("LOCALAPPDATA")
            .or_else(|| env::var_os("XDG_DATA_HOME"))
            .map(PathBuf::from)
            .or_else(|| env::home_dir().map(|home| home.join(".local/share")))
            .ok_or(())?;
        Ok(root.join("feature-maze/scores-v1.txt"))
    }

    /// Reads the exact text to compare against storage when the team submits.
    pub fn read_snapshot() -> Result<String, ()> {
        read_file(&score_file_path()?)
    }

    /// Treats a missing file as a first run and propagates other read failures.
    fn read_file(path: &Path) -> Result<String, ()> {
        match fs::read_to_string(path) {
            Ok(data) => Ok(data),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
            Err(_) => Err(()),
        }
    }

    /// Replaces the local board only if it still matches the snapshot from menu entry.
    pub fn write_if_unchanged(expected: &str, data: &str) -> Result<(), SaveError> {
        write_file(
            &score_file_path().map_err(|_| SaveError::Unavailable)?,
            expected,
            data,
        )
    }

    /// Holds the lock across the snapshot check and rename so competing saves cannot interleave.
    pub(super) fn write_file(path: &Path, expected: &str, data: &str) -> Result<(), SaveError> {
        let unavailable = |_| SaveError::Unavailable;
        fs::create_dir_all(path.parent().ok_or(SaveError::Unavailable)?).map_err(unavailable)?;
        // Lock a separate file so the lock survives replacing the score file.
        let lock = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))
            .map_err(unavailable)?;
        // A competing game instance must not block the frame loop.
        lock.try_lock().map_err(|_| SaveError::Unavailable)?;
        let scores_changed = read_file(path).map_err(|_| SaveError::Unavailable)? != expected;
        if scores_changed {
            return Err(SaveError::Changed);
        }
        let temp = path.with_extension("tmp");
        fs::write(&temp, data)
            .and_then(|_| fs::rename(temp, path))
            .map_err(unavailable)
    }
}

#[cfg(target_arch = "wasm32")]
mod storage {
    use super::SaveError;
    const KEY: &str = "feature-maze.scores.v1";

    /// Reports unavailable storage when the browser denies access for this origin.
    fn local_storage() -> Result<web_sys::Storage, ()> {
        web_sys::window()
            .ok_or(())?
            .local_storage()
            .map_err(|_| ())?
            .ok_or(())
    }

    /// Treats an absent key as an empty board while preserving browser access errors.
    pub fn read_snapshot() -> Result<String, ()> {
        Ok(local_storage()?
            .get_item(KEY)
            .map_err(|_| ())?
            .unwrap_or_default())
    }

    /// Rejects a stale snapshot. Another tab can still write between the check and the update.
    pub fn write_if_unchanged(expected: &str, data: &str) -> Result<(), SaveError> {
        let storage = local_storage().map_err(|_| SaveError::Unavailable)?;
        let current = storage.get_item(KEY).map_err(|_| SaveError::Unavailable)?;
        let scores_changed = current.as_deref().unwrap_or_default() != expected;
        if scores_changed {
            return Err(SaveError::Changed);
        }
        storage
            .set_item(KEY, data)
            .map_err(|_| SaveError::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Places the finish just below the next second to catch accidental rounding.
    fn ranked_run(seconds: u64) -> RunTimer {
        RunTimer {
            ranked: true,
            elapsed: Duration::from_secs(seconds) + Duration::from_millis(999),
        }
    }

    #[test]
    fn ties_preserve_submission_order_and_repeat_teams_after_reload() {
        let mut data = String::new();
        for (name, seconds, index) in [
            ("Fox", 75, 0),
            ("Oak", 70, 0),
            ("Fox", 70, 1),
            ("Bee", 80, 3),
        ] {
            let mut board = Victory::new(&ranked_run(seconds), &data);
            assert_eq!(board.current, Some(index));
            board.append_name_chars(name.chars());
            board.save_score_with(|expected, encoded| {
                assert_eq!(expected, data);
                data = encoded.into();
                Ok(())
            });
            assert_eq!(board.status, ScoreStatus::Saved);
            board.save_score_with(|_, _| panic!("duplicate submission"));
        }
        let mut board = Victory::new(&RunTimer::default(), &data);
        assert_eq!(board.current, None);
        board.save_score_with(|_, _| panic!("unranked run"));
        assert_eq!(
            board
                .scores
                .iter()
                .map(|s| (s.name.as_str(), s.seconds))
                .collect::<Vec<_>>(),
            [("Oak", 70), ("Fox", 70), ("Fox", 75), ("Bee", 80)]
        );
    }

    #[test]
    fn team_name_limits_and_failed_write_recovery() {
        let mut board = Victory::new(&ranked_run(10), "");
        board.append_name_chars([' ']);
        board.save_score_with(|_, _| panic!("empty name"));
        assert_eq!(board.status, ScoreStatus::NameRequired);
        board.backspace();
        board.append_name_chars("O'Neil-2! 12345678901234567890".chars());
        assert_eq!(board.team_name(), "O'Neil-2 12345678901");
        board.save_score_with(|_, _| Err(SaveError::Unavailable));
        assert!(board.has_pending_score());
        board.save_score_with(|_, data| {
            assert_eq!(parse_scores(data).unwrap()[0].name, "O'Neil-2 12345678901");
            Ok(())
        });
        assert!(!board.has_pending_score());
        board.save_score_with(|_, _| panic!("saved score must not be submitted twice"));
    }

    #[test]
    fn preview_and_save_use_the_same_team_name() {
        let mut board = Victory::new(&ranked_run(10), "");
        board.append_name_chars("  Foxx".chars());
        board.backspace();
        board.append_name_chars([' ']);
        assert_eq!(board.scores[0].name, "  Fox ");
        board.save_score_with(|_, data| {
            assert_eq!(data, format!("{HEADER}\n10\tFox\n"));
            Ok(())
        });
        board.backspace();
        board.append_name_chars(['x']);
        assert_eq!(board.team_name().trim(), "Fox");
    }

    #[test]
    fn invalid_scores_are_rejected_without_panicking() {
        for data in [
            "unknown",
            "feature-maze-v1\n-1\tFox",
            "feature-maze-v1\n3\t ",
            "feature-maze-v1\n3\tA\tB",
        ] {
            let mut board = Victory::new(&ranked_run(20), data);
            assert_eq!(board.status, ScoreStatus::Unreadable);
            assert!(!board.has_pending_score());
            board.save_score_with(|_, _| panic!("would overwrite corrupt data"));
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_stale_victory_cannot_overwrite_a_newer_score() {
        use std::{env, fs, time::SystemTime};

        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!(
            "feature-maze-scores-{}-{nonce}",
            std::process::id()
        ));
        let path = dir.join("scores-v1.txt");
        let save = |expected: &str, data: &str| storage::write_file(&path, expected, data);

        let mut first = Victory::new(&ranked_run(10), "");
        let mut stale = Victory::new(&ranked_run(20), "");
        first.append_name_chars("Fox".chars());
        stale.append_name_chars("Oak".chars());
        first.save_score_with(save);
        let lock = fs::File::options()
            .write(true)
            .open(path.with_extension("lock"))
            .unwrap();
        lock.lock().unwrap();
        stale.save_score_with(save);
        assert_eq!(
            stale.status,
            ScoreStatus::SaveFailed(SaveError::Unavailable)
        );
        drop(lock);
        stale.save_score_with(save);
        let saved_data = fs::read_to_string(path);
        fs::remove_dir_all(dir).unwrap();

        assert_eq!(first.status, ScoreStatus::Saved);
        assert!(stale.has_pending_score());
        assert_eq!(stale.status, ScoreStatus::SaveFailed(SaveError::Changed));
        assert_eq!(saved_data.unwrap(), format!("{HEADER}\n10\tFox\n"));
    }
}
