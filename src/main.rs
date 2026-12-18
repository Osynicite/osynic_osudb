use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, IsTerminal, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use osynic_osudb::prelude::*;
use serde_json::{Value, json};

#[derive(Parser, Debug)]
#[command(
    name = "osynic-osudb-cli",
    version,
    about = "Read-only inspection and validation for osu! database files",
    long_about = "Inspect, filter, export, and validate osu!.db, collection.db, scores.db, and standalone .osr files.\n\nHuman-readable output is the default. Pass --json to get stable JSON for scripts and agents. Source database files are never modified. Run with no arguments in a terminal, or use the interactive subcommand, for a guided menu. Commands with arguments never prompt."
)]
struct Cli {
    /// Emit machine-readable JSON instead of human-readable text.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Print a compact summary of a database or replay file.
    Inspect(InspectArgs),
    /// List beatmaps from an osu!.db file with optional filters.
    Beatmaps(BeatmapsArgs),
    /// List collections from a collection.db file.
    Collections(CollectionsArgs),
    /// List local scores from a scores.db file.
    Scores(ScoresArgs),
    /// Show metadata and replay actions from a standalone .osr file.
    Replay(ReplayArgs),
    /// Parse the whole file and report whether it is valid.
    Validate(ValidateArgs),
    /// Export the complete parsed entity tree as JSON.
    Export(ExportArgs),
    /// Launch a guided interactive menu for humans (requires a terminal).
    Interactive,
}

#[derive(Args, Debug)]
struct InspectArgs {
    #[command(flatten)]
    input: InputArgs,
}

#[derive(Args, Debug)]
struct BeatmapsArgs {
    #[command(flatten)]
    input: InputArgs,

    /// Maximum number of beatmaps to print; 0 means all.
    #[arg(long, default_value_t = 50)]
    limit: usize,

    /// Number of matching beatmaps to skip.
    #[arg(long, default_value_t = 0)]
    offset: usize,

    /// Only include beatmaps in this game mode.
    #[arg(long)]
    mode: Option<CliMode>,

    /// Case-insensitive substring match on the Unicode or ASCII artist field.
    #[arg(long)]
    artist: Option<String>,

    /// Case-insensitive substring match on the Unicode or ASCII title field.
    #[arg(long)]
    title: Option<String>,

    /// Case-insensitive substring match on the mapper name.
    #[arg(long)]
    creator: Option<String>,

    /// Case-insensitive substring match on artist, title, or mapper.
    #[arg(long)]
    search: Option<String>,

    /// Only include beatmaps whose preferred osu!standard star rating is at least this value.
    #[arg(long)]
    min_stars: Option<f64>,
}

#[derive(Args, Debug)]
struct CollectionsArgs {
    #[command(flatten)]
    input: InputArgs,

    /// Include every beatmap hash in the output.
    #[arg(long)]
    hashes: bool,
}

#[derive(Args, Debug)]
struct ScoresArgs {
    #[command(flatten)]
    input: InputArgs,

    /// Maximum number of beatmap groups to print; 0 means all.
    #[arg(long, default_value_t = 20)]
    limit: usize,

    /// Number of beatmap groups to skip.
    #[arg(long, default_value_t = 0)]
    offset: usize,

    /// Maximum number of scores to print per beatmap group; 0 means all.
    #[arg(long, default_value_t = 10)]
    limit_scores: usize,
}

#[derive(Args, Debug)]
struct ReplayArgs {
    #[command(flatten)]
    input: InputArgs,

    /// Maximum number of replay actions to print; 0 means all.
    #[arg(long, default_value_t = 50)]
    limit: usize,

    /// Number of replay actions to skip.
    #[arg(long, default_value_t = 0)]
    offset: usize,
}

#[derive(Args, Debug)]
struct ValidateArgs {
    #[command(flatten)]
    input: InputArgs,
}

#[derive(Args, Debug)]
struct ExportArgs {
    #[command(flatten)]
    input: InputArgs,

    /// Write JSON to this file instead of stdout.
    #[arg(long, value_name = "PATH")]
    output: Option<PathBuf>,

    /// Pretty-print the exported JSON.
    #[arg(long)]
    pretty: bool,

    /// Allow overwriting an existing --output file.
    #[arg(long)]
    force: bool,
}

#[derive(Args, Debug)]
struct InputArgs {
    /// Input file. The format is inferred from the filename or content when --type is omitted.
    #[arg(value_name = "FILE")]
    path: PathBuf,

    /// Force the input format instead of auto-detecting it.
    #[arg(long = "type", value_enum)]
    file_type: Option<FileType>,
}

#[derive(Copy, Clone, Debug, ValueEnum)]
enum FileType {
    #[value(name = "osu", alias = "osu-db", alias = "osudb")]
    Osu,
    #[value(name = "collection")]
    Collection,
    #[value(name = "scores")]
    Scores,
    #[value(name = "replay")]
    Replay,
}

#[derive(Copy, Clone, Debug, ValueEnum)]
enum CliMode {
    #[value(name = "standard", alias = "osu")]
    Standard,
    #[value(name = "taiko")]
    Taiko,
    #[value(name = "catch", alias = "ctb")]
    Catch,
    #[value(name = "mania")]
    Mania,
}

impl From<CliMode> for Mode {
    fn from(mode: CliMode) -> Self {
        match mode {
            CliMode::Standard => Mode::Standard,
            CliMode::Taiko => Mode::Taiko,
            CliMode::Catch => Mode::CatchTheBeat,
            CliMode::Mania => Mode::Mania,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum FileKind {
    Osu,
    Collection,
    Scores,
    Replay,
}

impl FileKind {
    fn label(self) -> &'static str {
        match self {
            FileKind::Osu => "osu_db",
            FileKind::Collection => "collection_db",
            FileKind::Scores => "scores_db",
            FileKind::Replay => "replay",
        }
    }
}

impl From<FileType> for FileKind {
    fn from(file_type: FileType) -> Self {
        match file_type {
            FileType::Osu => FileKind::Osu,
            FileType::Collection => FileKind::Collection,
            FileType::Scores => FileKind::Scores,
            FileType::Replay => FileKind::Replay,
        }
    }
}

enum ParsedInput {
    Osu(OsuDB),
    Collection(CollectionDB),
    Scores(ScoresDB),
    Replay(Replay),
}

impl ParsedInput {
    fn kind(&self) -> FileKind {
        match self {
            ParsedInput::Osu(_) => FileKind::Osu,
            ParsedInput::Collection(_) => FileKind::Collection,
            ParsedInput::Scores(_) => FileKind::Scores,
            ParsedInput::Replay(_) => FileKind::Replay,
        }
    }
}

fn main() -> ExitCode {
    let raw_args: Vec<_> = std::env::args_os().collect();
    if raw_args.len() == 1 && io::stdin().is_terminal() && io::stdout().is_terminal() {
        return finish(run_interactive());
    }

    let cli = Cli::parse();
    finish(run(cli.command, cli.json))
}

fn finish(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

fn run(command: Command, json_output: bool) -> Result<(), String> {
    match command {
        Command::Inspect(args) => inspect(&args, json_output),
        Command::Beatmaps(args) => beatmaps(&args, json_output),
        Command::Collections(args) => collections(&args, json_output),
        Command::Scores(args) => scores(&args, json_output),
        Command::Replay(args) => replay(&args, json_output),
        Command::Validate(args) => validate(&args, json_output),
        Command::Export(args) => export(&args),
        Command::Interactive => interactive_session(json_output),
    }
}

fn file_name_hint(path: &Path) -> Option<FileKind> {
    let name = path.file_name()?.to_string_lossy().to_lowercase();
    if name.ends_with(".osr") {
        return Some(FileKind::Replay);
    }
    if name.contains("collection") {
        return Some(FileKind::Collection);
    }
    if name.contains("scores") {
        return Some(FileKind::Scores);
    }
    if name.contains("osu!.db") || name.ends_with("osu.db") {
        return Some(FileKind::Osu);
    }
    None
}

fn parse_as(kind: FileKind, bytes: &[u8]) -> Result<ParsedInput, String> {
    match kind {
        FileKind::Osu => OsuDB::from_bytes(bytes)
            .map(ParsedInput::Osu)
            .map_err(|error| format!("invalid osu!.db: {error}")),
        FileKind::Collection => CollectionDB::from_bytes(bytes)
            .map(ParsedInput::Collection)
            .map_err(|error| format!("invalid collection.db: {error}")),
        FileKind::Scores => ScoresDB::from_bytes(bytes)
            .map(ParsedInput::Scores)
            .map_err(|error| format!("invalid scores.db: {error}")),
        FileKind::Replay => Replay::from_bytes(bytes)
            .map(ParsedInput::Replay)
            .map_err(|error| format!("invalid replay: {error}")),
    }
}

fn load_parsed(args: &InputArgs) -> Result<ParsedInput, String> {
    let bytes = fs::read(&args.path)
        .map_err(|error| format!("failed to read {}: {error}", args.path.display()))?;

    if let Some(file_type) = args.file_type {
        return parse_as(file_type.into(), &bytes)
            .map_err(|error| format!("{}: {error}", args.path.display()));
    }

    if let Some(hint) = file_name_hint(&args.path) {
        return parse_as(hint, &bytes).map_err(|error| {
            format!(
                "{}: {error}; pass --type to override detection",
                args.path.display()
            )
        });
    }

    let mut matches = Vec::new();
    for kind in [
        FileKind::Osu,
        FileKind::Collection,
        FileKind::Scores,
        FileKind::Replay,
    ] {
        if let Ok(parsed) = parse_as(kind, &bytes) {
            matches.push(parsed);
        }
    }

    match matches.len() {
        0 => Err(format!(
            "{}: not a recognizable osu! database or replay; pass --type",
            args.path.display()
        )),
        1 => Ok(matches.remove(0)),
        _ => Err(format!(
            "{}: file content matches multiple formats; pass --type (osu, collection, scores, replay)",
            args.path.display()
        )),
    }
}

fn write_json(value: &Value, pretty: bool) -> Result<(), String> {
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    let result = if pretty {
        serde_json::to_writer_pretty(&mut writer, value)
    } else {
        serde_json::to_writer(&mut writer, value)
    };
    result.map_err(|error| format!("failed to serialize JSON: {error}"))?;
    writeln!(writer).map_err(|error| format!("failed to write stdout: {error}"))?;
    writer
        .flush()
        .map_err(|error| format!("failed to flush stdout: {error}"))
}

fn page_bounds(total: usize, offset: usize, limit: usize) -> Range<usize> {
    let start = offset.min(total);
    let end = if limit == 0 {
        total
    } else {
        start.saturating_add(limit).min(total)
    };
    start..end
}

fn preferred_stars(beatmap: &Beatmap) -> Option<f64> {
    let ratings = &beatmap.std_ratings;
    ratings
        .iter()
        .find(|(mods, _)| mods.bits() == 0)
        .or_else(|| {
            ratings
                .iter()
                .max_by(|left, right| left.1.total_cmp(&right.1))
        })
        .map(|(_, stars)| *stars)
}

fn text_or_dash(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("-")
}

fn preferred_artist(beatmap: &Beatmap) -> &str {
    beatmap
        .artist_unicode
        .as_deref()
        .or(beatmap.artist_ascii.as_deref())
        .unwrap_or("-")
}

fn preferred_title(beatmap: &Beatmap) -> &str {
    beatmap
        .title_unicode
        .as_deref()
        .or(beatmap.title_ascii.as_deref())
        .unwrap_or("-")
}

fn contains_case_insensitive(haystack: &Option<String>, needle: &str) -> bool {
    haystack
        .as_deref()
        .is_some_and(|value| value.to_lowercase().contains(&needle.to_lowercase()))
}

fn format_stars(stars: Option<f64>) -> String {
    stars.map_or_else(
        || "-".to_owned(),
        |value| {
            if value == 0.0 {
                "0.00".to_owned()
            } else {
                format!("{value:.2}")
            }
        },
    )
}

fn beatmap_summary(index: usize, beatmap: &Beatmap) -> Value {
    json!({
        "index": index,
        "beatmap_id": beatmap.beatmap_id,
        "beatmapset_id": beatmap.beatmapset_id,
        "artist": preferred_artist(beatmap),
        "title": preferred_title(beatmap),
        "creator": beatmap.creator,
        "difficulty": beatmap.difficulty_name,
        "mode": beatmap.mode,
        "status": beatmap.status,
        "stars": preferred_stars(beatmap),
        "approach_rate": beatmap.approach_rate,
        "circle_size": beatmap.circle_size,
        "hp_drain": beatmap.hp_drain,
        "overall_difficulty": beatmap.overall_difficulty,
        "total_time": beatmap.total_time,
        "hash": beatmap.hash,
    })
}

fn replay_summary(replay: &Replay) -> Value {
    json!({
        "player_name": replay.player_name,
        "score": replay.score,
        "max_combo": replay.max_combo,
        "perfect_combo": replay.perfect_combo,
        "mods": replay.mods.bits(),
        "mode": replay.mode,
        "count_300": replay.count_300,
        "count_100": replay.count_100,
        "count_50": replay.count_50,
        "count_miss": replay.count_miss,
        "timestamp": replay.timestamp,
        "online_score_id": replay.online_score_id,
    })
}

fn inspect(args: &InspectArgs, json_output: bool) -> Result<(), String> {
    let parsed = load_parsed(&args.input)?;
    let path = args.input.path.display().to_string();

    match &parsed {
        ParsedInput::Osu(db) => {
            let mut modes = BTreeMap::<String, usize>::new();
            let mut statuses = BTreeMap::<String, usize>::new();
            let mut min_stars: Option<f64> = None;
            let mut max_stars: Option<f64> = None;
            for beatmap in &db.beatmaps {
                *modes.entry(format!("{:?}", beatmap.mode)).or_default() += 1;
                *statuses.entry(format!("{:?}", beatmap.status)).or_default() += 1;
                if let Some(stars) = preferred_stars(beatmap) {
                    min_stars = Some(min_stars.map_or(stars, |current| current.min(stars)));
                    max_stars = Some(max_stars.map_or(stars, |current| current.max(stars)));
                }
            }
            let summary = json!({
                "kind": FileKind::Osu.label(),
                "path": path,
                "version": db.version,
                "folder_count": db.folder_count,
                "player_name": db.player_name,
                "unban_date": db.unban_date,
                "user_permissions": db.user_permissions,
                "beatmap_count": db.beatmaps.len(),
                "modes": modes,
                "statuses": statuses,
                "min_stars": min_stars,
                "max_stars": max_stars,
            });
            if json_output {
                return write_json(&summary, false);
            }
            println!("kind: osu_db");
            println!("version: {}", db.version);
            println!("player: {}", db.player_name.as_deref().unwrap_or("-"));
            println!("beatmaps: {}", db.beatmaps.len());
            println!("folders: {}", db.folder_count);
            println!("modes: {modes:?}");
            println!("statuses: {statuses:?}");
            println!(
                "stars: {}..{}",
                format_stars(min_stars),
                format_stars(max_stars)
            );
        }
        ParsedInput::Collection(db) => {
            let hash_count: usize = db.collections.iter().map(|c| c.beatmap_hashes.len()).sum();
            let summary = json!({
                "kind": FileKind::Collection.label(),
                "path": path,
                "version": db.version,
                "collection_count": db.collections.len(),
                "beatmap_hash_count": hash_count,
            });
            if json_output {
                return write_json(&summary, false);
            }
            println!("kind: collection_db");
            println!("version: {}", db.version);
            println!("collections: {}", db.collections.len());
            println!("beatmap hashes: {hash_count}");
        }
        ParsedInput::Scores(db) => {
            let score_count: usize = db.beatmaps.iter().map(|group| group.scores.len()).sum();
            let summary = json!({
                "kind": FileKind::Scores.label(),
                "path": path,
                "version": db.version,
                "beatmap_count": db.beatmaps.len(),
                "score_count": score_count,
            });
            if json_output {
                return write_json(&summary, false);
            }
            println!("kind: scores_db");
            println!("version: {}", db.version);
            println!("beatmaps with scores: {}", db.beatmaps.len());
            println!("scores: {score_count}");
        }
        ParsedInput::Replay(replay) => {
            let action_count = replay.replay_data.as_ref().map_or(0, Vec::len);
            let summary = json!({
                "kind": FileKind::Replay.label(),
                "path": path,
                "version": replay.version,
                "mode": replay.mode,
                "player_name": replay.player_name,
                "beatmap_hash": replay.beatmap_hash,
                "score": replay.score,
                "max_combo": replay.max_combo,
                "perfect_combo": replay.perfect_combo,
                "mods": replay.mods.bits(),
                "timestamp": replay.timestamp,
                "action_count": action_count,
                "raw_replay_bytes": replay.raw_replay_data.as_ref().map_or(0, Vec::len),
                "online_score_id": replay.online_score_id,
            });
            if json_output {
                return write_json(&summary, false);
            }
            println!("kind: replay");
            println!("version: {}", replay.version);
            println!("mode: {:?}", replay.mode);
            println!("player: {}", replay.player_name.as_deref().unwrap_or("-"));
            println!("score: {}", replay.score);
            println!("max combo: {}", replay.max_combo);
            println!("actions: {action_count}");
            println!("timestamp: {}", replay.timestamp);
        }
    }

    Ok(())
}

fn beatmaps(args: &BeatmapsArgs, json_output: bool) -> Result<(), String> {
    if let Some(min_stars) = args.min_stars {
        if !min_stars.is_finite() {
            return Err("--min-stars must be a finite number".to_owned());
        }
    }

    let parsed = load_parsed(&args.input)?;
    let ParsedInput::Osu(db) = parsed else {
        return Err(format!(
            "{}: expected osu!.db, detected {}",
            args.input.path.display(),
            parsed.kind().label()
        ));
    };

    let mode = args.mode.map(Mode::from);
    let matched: Vec<(usize, &Beatmap)> = db
        .beatmaps
        .iter()
        .enumerate()
        .filter(|(_, beatmap)| {
            mode.is_none_or(|expected| beatmap.mode == expected)
                && args.artist.as_deref().is_none_or(|needle| {
                    contains_case_insensitive(&beatmap.artist_unicode, needle)
                        || contains_case_insensitive(&beatmap.artist_ascii, needle)
                })
                && args.title.as_deref().is_none_or(|needle| {
                    contains_case_insensitive(&beatmap.title_unicode, needle)
                        || contains_case_insensitive(&beatmap.title_ascii, needle)
                })
                && args
                    .creator
                    .as_deref()
                    .is_none_or(|needle| contains_case_insensitive(&beatmap.creator, needle))
                && args.search.as_deref().is_none_or(|needle| {
                    contains_case_insensitive(&beatmap.artist_unicode, needle)
                        || contains_case_insensitive(&beatmap.artist_ascii, needle)
                        || contains_case_insensitive(&beatmap.title_unicode, needle)
                        || contains_case_insensitive(&beatmap.title_ascii, needle)
                        || contains_case_insensitive(&beatmap.creator, needle)
                })
                && args.min_stars.is_none_or(|minimum| {
                    preferred_stars(beatmap).is_some_and(|stars| stars >= minimum)
                })
        })
        .collect();

    let total = matched.len();
    let bounds = page_bounds(total, args.offset, args.limit);
    let page = &matched[bounds.clone()];

    if json_output {
        let items: Vec<Value> = page
            .iter()
            .map(|(index, beatmap)| beatmap_summary(*index, beatmap))
            .collect();
        let payload = json!({
            "kind": FileKind::Osu.label(),
            "total": total,
            "offset": bounds.start,
            "limit": args.limit,
            "returned": page.len(),
            "items": items,
        });
        return write_json(&payload, false);
    }

    println!("beatmaps: {total} matched, showing {}", page.len());
    println!("index\tbeatmap_id\tstars\tmode\tartist - title [difficulty]");
    for (index, beatmap) in page {
        println!(
            "{index}\t{}\t{}\t{:?}\t{} - {} [{}]",
            beatmap.beatmap_id,
            format_stars(preferred_stars(beatmap)),
            beatmap.mode,
            preferred_artist(beatmap),
            preferred_title(beatmap),
            text_or_dash(&beatmap.difficulty_name)
        );
    }
    Ok(())
}

fn collections(args: &CollectionsArgs, json_output: bool) -> Result<(), String> {
    let parsed = load_parsed(&args.input)?;
    let ParsedInput::Collection(db) = parsed else {
        return Err(format!(
            "{}: expected collection.db, detected {}",
            args.input.path.display(),
            parsed.kind().label()
        ));
    };

    if json_output {
        let items: Vec<Value> = db
            .collections
            .iter()
            .map(|collection| {
                let mut item = json!({
                    "name": collection.name,
                    "beatmap_count": collection.beatmap_hashes.len(),
                });
                if args.hashes {
                    item["hashes"] = json!(collection.beatmap_hashes);
                }
                item
            })
            .collect();
        return write_json(
            &json!({
                "kind": FileKind::Collection.label(),
                "version": db.version,
                "total": db.collections.len(),
                "items": items,
            }),
            false,
        );
    }

    println!("collections: {}", db.collections.len());
    for (index, collection) in db.collections.iter().enumerate() {
        println!(
            "{index}\t{}\t{} hashes",
            text_or_dash(&collection.name),
            collection.beatmap_hashes.len()
        );
        if args.hashes {
            for hash in &collection.beatmap_hashes {
                println!("\t{}", text_or_dash(hash));
            }
        }
    }
    Ok(())
}

fn scores(args: &ScoresArgs, json_output: bool) -> Result<(), String> {
    let parsed = load_parsed(&args.input)?;
    let ParsedInput::Scores(db) = parsed else {
        return Err(format!(
            "{}: expected scores.db, detected {}",
            args.input.path.display(),
            parsed.kind().label()
        ));
    };

    let total_scores: usize = db.beatmaps.iter().map(|group| group.scores.len()).sum();
    let bounds = page_bounds(db.beatmaps.len(), args.offset, args.limit);

    if json_output {
        let items: Vec<Value> = db.beatmaps[bounds.clone()]
            .iter()
            .enumerate()
            .map(|(relative_index, group)| {
                let score_bounds = page_bounds(group.scores.len(), 0, args.limit_scores);
                let scores: Vec<Value> = group.scores[score_bounds.clone()]
                    .iter()
                    .map(replay_summary)
                    .collect();
                json!({
                    "index": bounds.start + relative_index,
                    "hash": group.hash,
                    "score_count": group.scores.len(),
                    "scores_offset": score_bounds.start,
                    "scores_limit": args.limit_scores,
                    "scores_returned": scores.len(),
                    "scores_truncated": score_bounds.end < group.scores.len(),
                    "scores": scores,
                })
            })
            .collect();
        return write_json(
            &json!({
                "kind": FileKind::Scores.label(),
                "version": db.version,
                "beatmap_count": db.beatmaps.len(),
                "total_scores": total_scores,
                "offset": bounds.start,
                "limit": args.limit,
                "returned": items.len(),
                "items": items,
            }),
            false,
        );
    }

    println!(
        "beatmaps with scores: {}, total scores: {total_scores}, showing {}",
        db.beatmaps.len(),
        bounds.len()
    );
    for (relative_index, group) in db.beatmaps[bounds.clone()].iter().enumerate() {
        println!(
            "{}\t{}\t{} scores",
            bounds.start + relative_index,
            text_or_dash(&group.hash),
            group.scores.len()
        );
        let score_bounds = page_bounds(group.scores.len(), 0, args.limit_scores);
        for score in &group.scores[score_bounds] {
            println!(
                "\t{}\tcombo {}\t{}\t{}",
                score.score,
                score.max_combo,
                score.player_name.as_deref().unwrap_or("-"),
                score.timestamp
            );
        }
    }
    Ok(())
}

fn replay(args: &ReplayArgs, json_output: bool) -> Result<(), String> {
    let parsed = load_parsed(&args.input)?;
    let ParsedInput::Replay(replay) = parsed else {
        return Err(format!(
            "{}: expected a standalone .osr replay, detected {}",
            args.input.path.display(),
            parsed.kind().label()
        ));
    };

    let actions = replay.replay_data.as_deref().unwrap_or(&[]);
    let bounds = page_bounds(actions.len(), args.offset, args.limit);
    let page = &actions[bounds.clone()];

    if json_output {
        return write_json(
            &json!({
                "kind": FileKind::Replay.label(),
                "version": replay.version,
                "mode": replay.mode,
                "player_name": replay.player_name,
                "beatmap_hash": replay.beatmap_hash,
                "replay_hash": replay.replay_hash,
                "score": replay.score,
                "max_combo": replay.max_combo,
                "perfect_combo": replay.perfect_combo,
                "mods": replay.mods.bits(),
                "count_300": replay.count_300,
                "count_100": replay.count_100,
                "count_50": replay.count_50,
                "count_geki": replay.count_geki,
                "count_katsu": replay.count_katsu,
                "count_miss": replay.count_miss,
                "timestamp": replay.timestamp,
                "online_score_id": replay.online_score_id,
                "raw_replay_bytes": replay.raw_replay_data.as_ref().map_or(0, Vec::len),
                "action_count": actions.len(),
                "offset": bounds.start,
                "limit": args.limit,
                "returned_actions": page.len(),
                "actions_truncated": bounds.end < actions.len(),
                "actions": page,
            }),
            false,
        );
    }

    println!("kind: replay");
    println!("version: {}", replay.version);
    println!("mode: {:?}", replay.mode);
    println!("player: {}", replay.player_name.as_deref().unwrap_or("-"));
    println!(
        "beatmap hash: {}",
        replay.beatmap_hash.as_deref().unwrap_or("-")
    );
    println!("score: {}", replay.score);
    println!("max combo: {}", replay.max_combo);
    println!("mods: {}", replay.mods.bits());
    println!("actions: {}", actions.len());
    println!("showing actions {}..{}", bounds.start, bounds.end);
    println!("delta\tx\ty\tz");
    for action in page {
        println!("{}\t{}\t{}\t{}", action.delta, action.x, action.y, action.z);
    }
    Ok(())
}

fn validate(args: &ValidateArgs, json_output: bool) -> Result<(), String> {
    let parsed = load_parsed(&args.input)?;
    let bytes = fs::metadata(&args.input.path)
        .map_err(|error| format!("failed to stat {}: {error}", args.input.path.display()))?
        .len();

    if json_output {
        return write_json(
            &json!({
                "valid": true,
                "kind": parsed.kind().label(),
                "path": args.input.path.display().to_string(),
                "bytes": bytes,
            }),
            false,
        );
    }

    println!(
        "OK: {} ({}, {bytes} bytes)",
        args.input.path.display(),
        parsed.kind().label()
    );
    Ok(())
}

fn export(args: &ExportArgs) -> Result<(), String> {
    let parsed = load_parsed(&args.input)?;
    let value = match parsed {
        ParsedInput::Osu(db) => serde_json::to_value(db),
        ParsedInput::Collection(db) => serde_json::to_value(db),
        ParsedInput::Scores(db) => serde_json::to_value(db),
        ParsedInput::Replay(replay) => serde_json::to_value(replay),
    }
    .map_err(|error| format!("failed to serialize full entity tree: {error}"))?;

    let Some(output) = &args.output else {
        return write_json(&value, args.pretty);
    };

    if output == &args.input.path {
        return Err("--output must not overwrite the input file".to_owned());
    }
    if output.exists() {
        let input_canonical = fs::canonicalize(&args.input.path).ok();
        let output_canonical = fs::canonicalize(output).ok();
        if input_canonical.is_some() && input_canonical == output_canonical {
            return Err("--output resolves to the input file; refusing to overwrite it".to_owned());
        }
        if !args.force {
            return Err(format!(
                "{} already exists; pass --force to overwrite it",
                output.display()
            ));
        }
    }

    let file = if args.force {
        File::create(output)
    } else {
        OpenOptions::new().write(true).create_new(true).open(output)
    }
    .map_err(|error| format!("failed to create {}: {error}", output.display()))?;

    let mut writer = BufWriter::new(file);
    let result = if args.pretty {
        serde_json::to_writer_pretty(&mut writer, &value)
    } else {
        serde_json::to_writer(&mut writer, &value)
    };
    result.map_err(|error| format!("failed to write {}: {error}", output.display()))?;
    writeln!(writer).map_err(|error| format!("failed to write {}: {error}", output.display()))?;
    writer
        .flush()
        .map_err(|error| format!("failed to flush {}: {error}", output.display()))?;

    println!(
        "exported {} ({}) to {}",
        args.input.path.display(),
        args.input
            .file_type
            .map_or("auto", |kind| file_kind_label(kind)),
        output.display()
    );
    Ok(())
}

fn file_kind_label(file_type: FileType) -> &'static str {
    match file_type {
        FileType::Osu => "osu",
        FileType::Collection => "collection",
        FileType::Scores => "scores",
        FileType::Replay => "replay",
    }
}

fn interactive_session(json_output: bool) -> Result<(), String> {
    if json_output {
        return Err(
            "interactive mode is for humans; pass a concrete subcommand with --json instead"
                .to_owned(),
        );
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(
            "interactive mode requires a terminal; pass a concrete subcommand or --help for non-interactive use"
                .to_owned(),
        );
    }
    run_interactive()
}

fn ask(prompt: &str) -> Result<String, String> {
    print!("{prompt}");
    io::stdout()
        .flush()
        .map_err(|error| format!("failed to flush stdout: {error}"))?;
    let mut line = String::new();
    let read = io::stdin()
        .read_line(&mut line)
        .map_err(|error| format!("failed to read input: {error}"))?;
    if read == 0 {
        println!();
        std::process::exit(0);
    }
    Ok(line.trim().to_owned())
}

fn ask_usize(prompt: &str, default: usize) -> Result<usize, String> {
    let answer = ask(prompt)?;
    if answer.is_empty() {
        return Ok(default);
    }
    answer
        .parse::<usize>()
        .map_err(|_| format!("expected a non-negative whole number, got \"{answer}\""))
}

fn ask_yes_no(prompt: &str) -> Result<bool, String> {
    let answer = ask(prompt)?.to_ascii_lowercase();
    Ok(matches!(answer.as_str(), "y" | "yes"))
}

fn parse_interactive_mode(answer: &str) -> Result<Option<CliMode>, String> {
    match answer.trim().to_ascii_lowercase().as_str() {
        "" | "any" | "all" => Ok(None),
        "standard" | "osu" => Ok(Some(CliMode::Standard)),
        "taiko" => Ok(Some(CliMode::Taiko)),
        "catch" | "ctb" => Ok(Some(CliMode::Catch)),
        "mania" => Ok(Some(CliMode::Mania)),
        other => Err(format!(
            "unknown mode \"{other}\"; use standard, taiko, catch, mania, or leave blank"
        )),
    }
}

fn list_local_candidates(required: Option<FileKind>) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(".") else {
        return Vec::new();
    };
    let mut candidates: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            file_name_hint(path).is_some_and(|hint| required.is_none_or(|kind| kind == hint))
        })
        .collect();
    candidates.sort_by_key(|path| {
        path.file_name()
            .unwrap_or_else(|| OsStr::new(""))
            .to_string_lossy()
            .to_ascii_lowercase()
    });
    candidates
}

fn interactive_pick_file(required: Option<FileKind>) -> Result<Option<PathBuf>, String> {
    loop {
        let candidates = list_local_candidates(required);
        let wanted = required.map_or("supported file", FileKind::label);
        println!("\nChoose a {wanted} in the current folder:");
        for (index, path) in candidates.iter().enumerate() {
            let name = path
                .file_name()
                .unwrap_or_else(|| OsStr::new(""))
                .to_string_lossy();
            let kind = file_name_hint(path).map_or("unknown", FileKind::label);
            println!("  {}) {name} [{kind}]", index + 1);
        }
        println!("  p) Enter another path");
        println!("  b) Back");

        let prompt = if candidates.is_empty() {
            "Path (or b): "
        } else {
            "Select a file [1]: "
        };
        let answer = ask(prompt)?;
        let lower = answer.to_ascii_lowercase();
        if matches!(lower.as_str(), "b" | "back" | "q" | "quit" | "exit") {
            return Ok(None);
        }
        if matches!(lower.as_str(), "p" | "path") {
            let typed = ask("Path: ")?;
            if typed.is_empty() {
                continue;
            }
            let path = PathBuf::from(typed);
            if path.is_file() {
                return Ok(Some(path));
            }
            println!("File not found: {}", path.display());
            continue;
        }
        if answer.is_empty() {
            if let Some(first) = candidates.first() {
                return Ok(Some(first.clone()));
            }
            continue;
        }
        if let Ok(index) = answer.parse::<usize>() {
            if (1..=candidates.len()).contains(&index) {
                return Ok(Some(candidates[index - 1].clone()));
            }
        }
        let path = PathBuf::from(&answer);
        if path.is_file() {
            return Ok(Some(path));
        }
        println!("Not a valid choice.");
    }
}

fn interactive_inspect() -> Result<(), String> {
    let Some(path) = interactive_pick_file(None)? else {
        return Ok(());
    };
    inspect(
        &InspectArgs {
            input: InputArgs {
                path,
                file_type: None,
            },
        },
        false,
    )
}

fn interactive_beatmaps() -> Result<(), String> {
    let Some(path) = interactive_pick_file(Some(FileKind::Osu))? else {
        return Ok(());
    };
    let mode = parse_interactive_mode(&ask(
        "Mode [any/standard/taiko/catch/mania] (blank = any): ",
    )?)?;
    let stars_answer = ask("Minimum stars (blank = any): ")?;
    let min_stars = if stars_answer.is_empty() {
        None
    } else {
        Some(
            stars_answer
                .parse::<f64>()
                .map_err(|_| format!("minimum stars must be a number, got \"{stars_answer}\""))?,
        )
    };
    if min_stars.is_some_and(|value| !value.is_finite()) {
        return Err("minimum stars must be a finite number".to_owned());
    }
    let search_answer = ask("Text filter on artist/title/creator (blank = all): ")?;
    let search = (!search_answer.is_empty()).then_some(search_answer);
    let limit = ask_usize("Beatmaps to show [20]: ", 20)?;

    beatmaps(
        &BeatmapsArgs {
            input: InputArgs {
                path,
                file_type: None,
            },
            limit,
            offset: 0,
            mode,
            artist: None,
            title: None,
            creator: None,
            search,
            min_stars,
        },
        false,
    )
}

fn interactive_collections() -> Result<(), String> {
    let Some(path) = interactive_pick_file(Some(FileKind::Collection))? else {
        return Ok(());
    };
    let hashes = ask_yes_no("Show all beatmap hashes? [y/N]: ")?;
    collections(
        &CollectionsArgs {
            input: InputArgs {
                path,
                file_type: None,
            },
            hashes,
        },
        false,
    )
}

fn interactive_scores() -> Result<(), String> {
    let Some(path) = interactive_pick_file(Some(FileKind::Scores))? else {
        return Ok(());
    };
    let limit = ask_usize("Beatmap groups to show [10]: ", 10)?;
    let limit_scores = ask_usize("Scores per group [5]: ", 5)?;
    scores(
        &ScoresArgs {
            input: InputArgs {
                path,
                file_type: None,
            },
            limit,
            offset: 0,
            limit_scores,
        },
        false,
    )
}

fn interactive_replay() -> Result<(), String> {
    let Some(path) = interactive_pick_file(Some(FileKind::Replay))? else {
        return Ok(());
    };
    let limit = ask_usize("Replay actions to show [20]: ", 20)?;
    replay(
        &ReplayArgs {
            input: InputArgs {
                path,
                file_type: None,
            },
            limit,
            offset: 0,
        },
        false,
    )
}

fn interactive_validate() -> Result<(), String> {
    let Some(path) = interactive_pick_file(None)? else {
        return Ok(());
    };
    validate(
        &ValidateArgs {
            input: InputArgs {
                path,
                file_type: None,
            },
        },
        false,
    )
}

fn default_export_path(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(OsStr::to_str)
        .filter(|value| !value.is_empty())
        .unwrap_or("export");
    let parent = input
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    parent.join(format!("{stem}.json"))
}

fn interactive_export() -> Result<(), String> {
    let Some(path) = interactive_pick_file(None)? else {
        return Ok(());
    };
    let default_output = default_export_path(&path);
    let answer = ask(&format!(
        "Output JSON file [{}]: ",
        default_output.display()
    ))?;
    let output = if answer.is_empty() {
        default_output
    } else {
        PathBuf::from(answer)
    };

    let mut force = false;
    if output.exists() {
        let input_canonical = fs::canonicalize(&path).ok();
        let output_canonical = fs::canonicalize(&output).ok();
        if input_canonical.is_some() && input_canonical == output_canonical {
            return Err("output resolves to the input file; refusing to overwrite it".to_owned());
        }
        if !ask_yes_no(&format!(
            "{} already exists. Overwrite? [y/N]: ",
            output.display()
        ))? {
            println!("Not overwritten.");
            return Ok(());
        }
        force = true;
    }

    export(&ExportArgs {
        input: InputArgs {
            path,
            file_type: None,
        },
        output: Some(output),
        pretty: true,
        force,
    })
}

fn run_interactive() -> Result<(), String> {
    println!("Osynic Osudb CLI");
    println!(
        "Read-only inspection for osu! databases. Supported files in this folder are offered automatically."
    );

    loop {
        println!();
        println!("What would you like to do?");
        println!("  1) Inspect a file");
        println!("  2) Browse beatmaps");
        println!("  3) Browse collections");
        println!("  4) Browse scores");
        println!("  5) Show a replay");
        println!("  6) Validate a file");
        println!("  7) Export JSON");
        println!("  0) Exit");

        let choice = ask("Select [0-7]: ")?;
        let result = match choice.to_ascii_lowercase().as_str() {
            "0" | "q" | "quit" | "exit" => {
                println!("Bye.");
                break;
            }
            "1" => interactive_inspect(),
            "2" => interactive_beatmaps(),
            "3" => interactive_collections(),
            "4" => interactive_scores(),
            "5" => interactive_replay(),
            "6" => interactive_validate(),
            "7" => interactive_export(),
            _ => {
                println!("Please enter a number from 0 to 7.");
                continue;
            }
        };
        if let Err(error) = result {
            eprintln!("error: {error}");
        }
    }

    Ok(())
}
