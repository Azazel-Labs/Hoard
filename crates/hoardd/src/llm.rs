//! Optional LLM tagging pass over a pack, via any OpenAI-compatible `/chat/completions` endpoint:
//! `OpenAI`, `OpenRouter`, Ollama, llama.cpp server, vLLM, LM Studio, … Point it at Ollama for a fully
//! offline setup, or at a hosted model for better results.
//!
//! The model sees the pack's context (store page text, README), paths, metadata and the rule tags (plus a numbered
//! contact sheet of thumbnails when vision is on) and returns nicer names, a category, a short description and
//! extra tags. Its tags are stored with `source = ai` and lower confidence; it never removes or overrides rule or
//! human tags. Variant families (`whoosh_01..12`) are sent once and the answer is shared by every member.

use std::fmt::Write as _;

use anyhow::{Context, Result, bail};
use base64::Engine as _;
use hoard_core::{PackStatus, TagSource};
use rusqlite::{OptionalExtension as _, params};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::db;
use crate::i18n::tr;
use crate::tagger::CATEGORIES;

const LLM_CONFIDENCE: f32 = 0.7;
/// Tiles per contact sheet (4x4 at 192 px is a 784 px image).
const MAX_IMAGES_PER_BATCH: usize = 16;
const SHEET_CELL: u32 = 192;
const SHEET_COLS: u32 = 4;
/// Pack context included per batch, in characters.
const CONTEXT_CHARS: usize = 2500;

#[derive(Debug)]
struct Row {
    id: String,
    path: String,
    kind: String,
    meta: Value,
    tags: Vec<String>,
    thumb: Option<String>,
    /// Multi-view sheet of a model, preferred over the thumbnail for vision.
    views: Option<String>,
    human_edited: bool,
    family: Option<String>,
    /// Nothing has described it yet (no AI or human tags, no AI description), and it's something you'd browse for.
    untagged: bool,
}

#[derive(Debug, Deserialize, Default)]
struct Reply {
    #[serde(default)]
    pack: Option<PackReply>,
    #[serde(default)]
    assets: Vec<AssetReply>,
}

#[derive(Debug, Clone, Deserialize)]
struct PackReply {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct AssetReply {
    i: usize,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

fn system_prompt(tree: &str) -> String {
    let tree = if tree.is_empty() { String::new() } else { format!("Tag tree (a tag: what it goes under):\n{tree}") };
    format!(
        "You catalog game-development assets (textures, sprites, audio, music, 3D models, fonts, shaders) for a \
         searchable asset library. For each numbered file you get its path inside the pack, its kind, measured \
         metadata and tags an offline tagger already assigned. Reply with JSON only:\n\
         {{\"pack\": {{\"title\": str, \"description\": str, \"tags\": [str]}} | null,\n \
         \"assets\": [{{\"i\": int, \"name\": str, \"category\": str, \"description\": str, \"tags\": [str]}}]}}\n\
         Rules:\n{}\
         - Include `pack` only when asked; otherwise null.\n{tree}",
        tagging_rules()
    )
}

/// The most tags of the tag tree a tagger is shown.
const TREE_SHOWN: usize = 300;

/// What goes under what among the library's tags, as `tagging_rules` refers to it: each tag that goes under broader
/// ones, with them (`sedan` under `car`), at most [`TREE_SHOWN`] of them.
pub(crate) fn tag_tree_map(pairs: &[(String, String)]) -> std::collections::BTreeMap<String, Vec<String>> {
    let mut under = std::collections::BTreeMap::<String, Vec<String>>::new();
    for (tag, parent) in pairs {
        if under.len() < TREE_SHOWN || under.contains_key(tag) {
            under.entry(tag.clone()).or_default().push(parent.clone());
        }
    }
    under
}

/// [`tag_tree_map`] as lines for a prompt: `- sedan: car`.
fn tag_tree_lines(pairs: &[(String, String)]) -> String {
    tag_tree_map(pairs).iter().fold(String::new(), |mut out, (tag, parents)| {
        let _ = writeln!(out, "- {tag}: {}", parents.join(", "));
        out
    })
}

/// Tags taken out of `tags` when a narrower one is there too: with sedan under car, `car, sedan` is `sedan`.
fn narrowest(tags: &mut Vec<String>, tree: &db::Tree) {
    let broader: Vec<String> = tags.iter().flat_map(|t| tree.broader(t)).cloned().collect();
    tags.retain(|t| !broader.contains(t));
}

/// How to name, categorize, describe and tag an asset: the built-in tagger's rules, also handed to an agent tagging
/// over MCP (see `crate::mcp`).
pub(crate) fn tagging_rules() -> String {
    format!(
        "- name: short human title, e.g. \"Footstep on gravel 3\". No file extensions.\n\
         - category: exactly one of: {}.\n\
         - description: 1-3 sentences: what it is, what it looks or sounds like, and how a game might use it. \
           Music: mood, instruments, tempo and where it fits (menu, combat, exploration, ambience). Add detail \
           only where the path, metadata, context or image supports it; one plain sentence is fine otherwise.\n\
         - tags: 3-8 lowercase kebab-case tags people would search for. Prefer these namespaces when they fit: \
           style:, theme:, mood:, genre:, material:, subject words (e.g. footsteps, sword, tree). Don't repeat \
           format/resolution facts; those are known.\n\
         - Some tags go under broader ones (the tag tree, when there is one: sedan under car under vehicle). Use \
           the narrowest that fits and leave out the ones it goes under; finding a broader tag finds it anyway.\n\
         - Sound effects: add one ucs:<category>/<subcategory> tag from the Universal Category System, lowercase \
           kebab-case, e.g. ucs:footsteps/gravel, ucs:magic/elemental, ucs:user-interface/click. Skip if unsure.\n\
         - A file marked \"+N variants\" stands for a family of near-identical takes; describe the family.\n\
         - Pack context (store page, README) explains what the files are for; use it, but trust the file over it.\n\
         - Only describe what the path, metadata, context or image supports. If unsure, keep it generic.\n\
         - Images: a contact sheet; each tile's white number is its file number. Model tiles show four views.\n",
        CATEGORIES.join(", ")
    )
}

fn summarize_meta(meta: &Value) -> String {
    let keys = [
        "width",
        "height",
        "alpha",
        "tileable",
        "duration_secs",
        "channels",
        "sample_rate",
        "title",
        "artist",
        "genre",
        "triangles",
        "skins",
        "animations",
        "has_animation",
        "has_deformers",
        "color",
        "description",
        "keywords",
        "ucs_category",
        "ucs_subcategory",
        "library",
        "tempo_bpm",
        "one_shot",
        "loop_start",
        "ue_class",
        "ue_engine",
    ];
    let mut out = String::new();
    for k in keys {
        if let Some(v) = meta.get(k).filter(|v| !v.is_null()) {
            let v = v.to_string();
            let v: String = v.trim_matches('"').chars().take(160).collect();
            let _ = write!(out, "{k}={v} ");
        }
    }
    out.trim_end().to_owned()
}

fn load_rows(conn: &rusqlite::Connection, pack_id: &str) -> Result<Vec<Row>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT a.id, a.path, a.kind, a.meta, a.thumb_hash, a.human_edited,
                COALESCE((SELECT group_concat(tag, ' ') FROM asset_tags t
                          WHERE t.asset_id = a.id AND t.source != 'meta'), ''),
                (SELECT family_key FROM asset_family f WHERE f.asset_id = a.id),
                (SELECT blob_hash FROM derivatives d WHERE d.asset_id = a.id AND d.kind = 'views'),
                ({UNTAGGED} AND {} AND NOT {})
         FROM assets a WHERE a.pack_id = ?1 ORDER BY a.path",
        db::LIVE,
        db::SUPPORTING
    ))?;
    let rows = stmt
        .query_map([pack_id], |r| {
            let meta: String = r.get(3)?;
            let tags: String = r.get(6)?;
            Ok(Row {
                id: r.get(0)?,
                path: r.get(1)?,
                kind: r.get(2)?,
                meta: serde_json::from_str(&meta).unwrap_or_default(),
                thumb: r.get(4)?,
                human_edited: r.get::<_, i64>(5)? != 0,
                tags: tags.split_whitespace().map(str::to_owned).collect(),
                family: r.get(7)?,
                views: r.get(8)?,
                untagged: r.get::<_, i64>(9)? != 0,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// One model an AI service offers, for the Settings dialog's model list.
#[derive(Debug, serde::Serialize)]
pub(crate) struct ModelInfo {
    pub(crate) id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    /// Whether it takes images, when the service says (`OpenRouter` does).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) vision: Option<bool>,
}

/// Ask an OpenAI-compatible service which models it has (`GET {base}/models`). Also how Settings tests a connection.
pub(crate) async fn list_models(http: &reqwest::Client, base: &str, key: Option<&str>) -> Result<Vec<ModelInfo>> {
    let base = base.trim().trim_end_matches('/');
    let mut req = http.get(format!("{base}/models")).timeout(std::time::Duration::from_secs(20));
    if let Some(key) = key {
        req = req.bearer_auth(key);
        // Anthropic's own model list wants its key header; its chat endpoint takes the bearer.
        if base.contains("api.anthropic.com") {
            req = req.header("x-api-key", key).header("anthropic-version", "2023-06-01");
        }
    }
    let resp = req.send().await.with_context(|| tr!("error-ai-unreachable", url = base))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        bail!(tr!("error-ai-key-refused", url = base, status = status.to_string()));
    }
    if !status.is_success() {
        bail!(tr!(
            "error-ai-answered",
            url = base,
            status = status.to_string(),
            reason = text.chars().take(300).collect::<String>()
        ));
    }
    let v: Value = serde_json::from_str(&text).with_context(|| tr!("error-ai-not-json", url = base))?;
    Ok(parse_models(&v))
}

fn parse_models(v: &Value) -> Vec<ModelInfo> {
    // OpenAI and most others: {"data": [...]}; Ollama's native list: {"models": [...]}.
    let list = v["data"].as_array().or_else(|| v["models"].as_array()).cloned().unwrap_or_default();
    let mut out: Vec<ModelInfo> = list
        .iter()
        .filter_map(|m| {
            let id = m["id"].as_str().or_else(|| m["name"].as_str())?;
            // Gemini lists "models/gemini-…" but takes the bare name.
            let id = id.strip_prefix("models/").unwrap_or(id).to_owned();
            let name =
                m["display_name"].as_str().or_else(|| m["name"].as_str()).filter(|n| *n != id).map(str::to_owned);
            let vision = m["architecture"]["input_modalities"]
                .as_array()
                .map(|mods| mods.iter().any(|x| x.as_str() == Some("image")));
            Some(ModelInfo { id, name, vision })
        })
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out.dedup_by(|a, b| a.id == b.id);
    out
}

async fn chat(state: &AppState, messages: Value) -> Result<Reply> {
    let cfg = state.settings.get();
    if cfg.llm_chatgpt {
        let model = cfg.llm_model.as_deref().context("no LLM model is set")?;
        return parse_reply(&crate::chatgpt::chat(state, model, &messages).await?);
    }
    let base = cfg.llm_url.as_deref().context("LLM not configured")?.trim_end_matches('/');
    let url = format!("{base}/chat/completions");
    let mut body = json!({
        "model": cfg.llm_model.as_deref().context("no LLM model is set")?,
        "messages": messages,
        "temperature": 0.2,
        "response_format": { "type": "json_object" },
    });
    for attempt in 0..2 {
        let mut req = state.http.post(&url).json(&body);
        if let Some(key) = &cfg.llm_api_key {
            req = req.bearer_auth(key);
        }
        let resp = req.send().await.context("LLM request failed")?;
        let status = resp.status();
        let text = resp.text().await?;
        if status == reqwest::StatusCode::BAD_REQUEST && attempt == 0 && text.contains("response_format") {
            // Some servers don't support JSON mode; the prompt already demands JSON.
            if let Some(o) = body.as_object_mut() {
                o.remove("response_format");
            }
            continue;
        }
        if !status.is_success() {
            bail!("LLM returned {status}: {}", text.chars().take(500).collect::<String>());
        }
        let v: Value = serde_json::from_str(&text).context("LLM response is not JSON")?;
        let content = v["choices"][0]["message"]["content"].as_str().context("LLM response has no message content")?;
        return parse_reply(content);
    }
    bail!("LLM request failed")
}

/// Models sometimes wrap JSON in prose or code fences; take the outermost object.
fn parse_reply(content: &str) -> Result<Reply> {
    let start = content.find('{').context("no JSON object in LLM reply")?;
    let end = content.rfind('}').context("no JSON object in LLM reply")?;
    Ok(serde_json::from_str(&content[start..=end])?)
}

/// One entry the model sees: a file, or the representative of a variant family.
struct Entry<'a> {
    row: &'a Row,
    /// Every asset the answer applies to (the representative first), with its `human_edited` flag.
    targets: Vec<(String, bool)>,
}

/// Collapse variant families to their first member.
fn entries(rows: &[Row]) -> Vec<Entry<'_>> {
    let mut out: Vec<Entry<'_>> = Vec::new();
    let mut family_at: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for r in rows {
        if let Some(f) = r.family.as_deref() {
            if let Some(&i) = family_at.get(f) {
                out[i].targets.push((r.id.clone(), r.human_edited));
                continue;
            }
            family_at.insert(f, out.len());
        }
        out.push(Entry { row: r, targets: vec![(r.id.clone(), r.human_edited)] });
    }
    out
}

fn context_block(ctx: &hoard_core::PackContext) -> String {
    let mut out = String::new();
    if let Some(s) = &ctx.store {
        let _ = writeln!(out, "Store: {s}{}", ctx.license_tier.as_ref().map_or_default(|t| format!(" ({t} license)")));
    }
    let mut left = CONTEXT_CHARS;
    for (label, text) in [("Store page", &ctx.store_text), ("README", &ctx.readme)] {
        if let Some(t) = text.as_deref().filter(|_| left > 200) {
            let t: String = t.chars().take(left).collect();
            left = left.saturating_sub(t.chars().count());
            let _ = writeln!(out, "{label}:\n{}", t.trim());
        }
    }
    out
}

/// A numbered contact sheet of the batch's thumbnails (multi-view sheets for models), as a PNG data URL.
async fn batch_sheet(state: &AppState, batch: &[Entry<'_>]) -> Option<String> {
    let sheet = sheet_png(state, batch).await?;
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&sheet)))
}

/// [`batch_sheet`] as PNG bytes.
async fn sheet_png(state: &AppState, batch: &[Entry<'_>]) -> Option<Vec<u8>> {
    let mut tiles = Vec::new();
    for (i, e) in batch.iter().enumerate() {
        if e.row.views.is_none() && crate::text_thumbs::is_silhouette(&e.row.path, &e.row.kind) {
            continue;
        }
        let Some(hash) = e.row.views.as_ref().or(e.row.thumb.as_ref()) else { continue };
        let Ok(bytes) = state.blobs.read_all(hash).await else { continue };
        let Ok(img) = image::load_from_memory(&bytes) else { continue };
        tiles.push((i, img.to_rgba8()));
        if tiles.len() == MAX_IMAGES_PER_BATCH {
            break;
        }
    }
    if tiles.is_empty() {
        return None;
    }
    crate::heavy::run("contact-sheet", move || {
        crate::analyze::png_bytes(crate::sheet::contact_sheet(&tiles, SHEET_CELL, SHEET_COLS))
    })
    .await
    .ok()?
    .ok()
}

pub(crate) async fn tag_pack(state: &AppState, pack_id: &str) -> Result<()> {
    crate::context::fill_store_text(state, pack_id).await;
    let pid = pack_id.to_owned();
    let (pack, ctx, rows, tree) = db::call(&state.pool, move |c| {
        let pack = db::get_pack(c, &pid)?.context("pack not found")?;
        Ok((pack, db::pack_context(c, &pid)?, load_rows(c, &pid)?, db::tag_tree(c)?))
    })
    .await?;
    let system = system_prompt(&tag_tree_lines(&tree));
    let pack_ctx = context_block(&ctx);
    let entries = entries(&rows);

    let batch_size = state.settings.get().llm_batch;
    let mut done = 0;
    for (batch_no, batch) in entries.chunks(batch_size).enumerate() {
        crate::activity::job_progress(
            crate::jobs::LLM_TAG,
            Some(pack_id),
            batch_no * batch_size,
            entries.len(),
            "assets",
        );
        let ask_pack = batch_no == 0;
        let mut listing = format!(
            "Pack: {}\nLicense: {}\n{pack_ctx}{}\nFiles:\n",
            pack.name,
            pack.license.as_deref().unwrap_or("unknown"),
            if ask_pack { "Also fill in `pack`." } else { "Set `pack` to null." }
        );
        for (i, e) in batch.iter().enumerate() {
            let r = e.row;
            let variants = match e.targets.len() {
                1 => String::new(),
                n => format!(" (+{} variants)", n - 1),
            };
            let _ = writeln!(
                listing,
                "{i} | {}{variants} | {} | {} | tags: {}",
                r.path,
                r.kind,
                summarize_meta(&r.meta),
                r.tags.join(" ")
            );
        }

        let mut content = vec![json!({ "type": "text", "text": listing })];
        if state.settings.get().llm_vision
            && let Some(url) = batch_sheet(state, batch).await
        {
            content.push(json!({ "type": "image_url", "image_url": { "url": url } }));
        }
        let messages = json!([
            { "role": "system", "content": system },
            { "role": "user", "content": content },
        ]);

        let reply = chat(state, messages).await?;
        let targets: Vec<Vec<(String, bool)>> = batch.iter().map(|e| e.targets.clone()).collect();
        done += targets.iter().map(Vec::len).sum::<usize>() as i64;
        let pid = pack_id.to_owned();
        db::call(&state.pool, move |c| {
            let pack = reply.pack.filter(|_| ask_pack).map(|p| (pid.as_str(), p));
            apply_reply(c, pack, &targets, reply.assets)?;
            c.prepare_cached("UPDATE packs SET files_done = ?2 WHERE id = ?1")?.execute(params![pid, done])?;
            Ok(())
        })
        .await?;
    }

    let pid = pack_id.to_owned();
    db::call(&state.pool, move |c| db::set_pack_status(c, &pid, PackStatus::Ready, None)).await
}

/// Not yet described by an AI or a person (SQL over `assets a`). Rule and metadata tags don't count; an asset a
/// person has reviewed counts as described.
const UNTAGGED: &str = "NOT EXISTS (SELECT 1 FROM asset_tags t WHERE t.asset_id = a.id \
     AND t.source IN ('ai', 'llm', 'human')) AND a.ai_description IS NULL AND a.reviewed_at IS NULL";

/// Find a live pack by id or name: exact (any case) first, then the newest whose name contains `want`.
fn find_pack(c: &rusqlite::Connection, want: &str) -> Result<Option<String>> {
    let id = c
        .prepare_cached(
            "SELECT id FROM (
               SELECT id, 0 AS rank, created_at FROM packs
                WHERE archived_at IS NULL AND (id = ?1 OR lower(name) = lower(?1))
               UNION ALL
               SELECT id, 1, created_at FROM packs WHERE archived_at IS NULL AND instr(lower(name), lower(?1)) > 0)
             ORDER BY rank, created_at DESC LIMIT 1",
        )?
        .query_row([want], |r| r.get(0))
        .optional()?;
    Ok(id)
}

/// Assets nothing has described yet, as SQL over `assets a`.
fn untagged_sql() -> String {
    format!("{UNTAGGED} AND {} AND NOT {}", db::LIVE, db::SUPPORTING)
}

/// The next files an agent should describe: up to `limit` (a variant family counts once) from `pack`, or from the
/// newest pack that has any, skipping the first `skip`. The JSON names the pack, its context and each file, numbered
/// like the tiles on the contact sheet (PNG) that comes with it. `Ok(None)` when no pack has anything left.
pub(crate) async fn next_untagged(
    state: &AppState,
    pack: Option<String>,
    skip: usize,
    limit: usize,
) -> Result<Option<(Value, Option<Vec<u8>>)>> {
    let found = db::call(&state.pool, move |c| {
        let pid = if let Some(want) = pack {
            find_pack(c, &want)?.with_context(|| format!("no pack called {want:?}; list_packs shows them"))?
        } else {
            let sql = format!(
                "SELECT p.id FROM packs p WHERE p.archived_at IS NULL
                    AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND {})
                  ORDER BY p.created_at DESC LIMIT 1",
                untagged_sql()
            );
            let Some(id) = c.prepare_cached(&sql)?.query_row([], |r| r.get::<_, String>(0)).optional()? else {
                return Ok(None);
            };
            id
        };
        let pack = db::get_pack(c, &pid)?.context("pack not found")?;
        let other_packs: i64 = c
            .prepare_cached(&format!(
                "SELECT COUNT(DISTINCT a.pack_id) FROM assets a WHERE a.pack_id != ?1 AND {}",
                untagged_sql()
            ))?
            .query_row([&pid], |r| r.get(0))?;
        Ok(Some((pack, db::pack_context(c, &pid)?, load_rows(c, &pid)?, other_packs, db::tag_tree(c)?)))
    })
    .await?;
    let Some((pack, ctx, rows, other_packs, tree)) = found else { return Ok(None) };
    let rows: Vec<Row> = rows.into_iter().filter(|r| r.untagged).collect();
    let mut batch = entries(&rows);
    let total = batch.len();
    batch.drain(..skip.min(total));
    batch.truncate(limit.clamp(1, MAX_IMAGES_PER_BATCH));
    let left = total.saturating_sub(skip + batch.len());
    let files: Vec<Value> = batch
        .iter()
        .enumerate()
        .map(|(n, e)| {
            let r = e.row;
            let mut f = json!({
                "n": n,
                "id": r.id,
                "path": r.path,
                "kind": r.kind,
                "facts": summarize_meta(&r.meta),
                "tags": r.tags,
            });
            if e.targets.len() > 1 {
                f["variants"] = json!(e.targets.len() - 1);
            }
            f
        })
        .collect();
    let sheet = sheet_png(state, &batch).await;
    let next = if files.is_empty() {
        "Nothing left in this pack.".to_owned()
    } else {
        format!(
            "Describe every file, then call save_tags with each one's id{}. The white numbers on the contact sheet \
             are the files' `n`.",
            if pack.description.is_none() { ", plus `pack` (it has no description yet)" } else { "" }
        )
    };
    let mut out = json!({
        "pack": {
            "id": pack.id,
            "name": pack.name,
            "license": pack.license,
            "description": pack.description,
            "tags": pack.tags,
        },
        "files": files,
        "left_in_pack_after_these": left,
        "other_packs_with_untagged_files": other_packs,
        "next": next,
    });
    let context = context_block(&ctx);
    if !context.is_empty() {
        out["pack"]["context"] = json!(context);
    }
    if !tree.is_empty() {
        out["tag_tree"] = json!(tag_tree_map(&tree));
    }
    Ok(Some((out, sheet)))
}

/// One asset as an agent described it.
#[derive(Debug, Deserialize)]
pub(crate) struct Described {
    id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

/// A pack as an agent described it.
#[derive(Debug, Deserialize)]
pub(crate) struct PackDescribed {
    id: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

/// Store an agent's descriptions exactly as the built-in tagger stores its own: AI tags, the AI description, and a
/// name and category unless a person has edited the asset. Each answer covers the asset's whole variant family.
/// Returns how many assets changed and the ids that weren't found.
pub(crate) async fn save_described(
    state: &AppState,
    pack: Option<PackDescribed>,
    assets: Vec<Described>,
) -> Result<(usize, Vec<String>)> {
    db::call(&state.pool, move |c| {
        let mut targets = Vec::new();
        let mut replies = Vec::new();
        let mut unknown = Vec::new();
        {
            let mut stmt = c.prepare(
                "SELECT id, human_edited FROM assets WHERE id = ?1
                  UNION ALL
                 SELECT m.id, m.human_edited FROM asset_family f
                   JOIN asset_family g ON g.family_key = f.family_key AND g.asset_id != f.asset_id
                   JOIN assets m ON m.id = g.asset_id
                  WHERE f.asset_id = ?1",
            )?;
            for d in assets {
                let members: Vec<(String, bool)> = stmt
                    .query_map([&d.id], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? != 0)))?
                    .collect::<rusqlite::Result<_>>()?;
                if members.first().is_none_or(|(id, _)| *id != d.id) {
                    unknown.push(d.id);
                    continue;
                }
                replies.push(AssetReply {
                    i: targets.len(),
                    name: d.name,
                    category: d.category,
                    description: d.description,
                    tags: d.tags,
                });
                targets.push(members);
            }
        }
        let changed = targets.iter().map(Vec::len).sum();
        let pack = pack.map(|p| (p.id, PackReply { title: None, description: p.description, tags: p.tags }));
        apply_reply(c, pack.as_ref().map(|(id, p)| (id.as_str(), p.clone())), &targets, replies)?;
        Ok((changed, unknown))
    })
    .await
}

fn apply_reply(
    c: &mut db::Conn,
    pack: Option<(&str, PackReply)>,
    targets: &[Vec<(String, bool)>],
    assets: Vec<AssetReply>,
) -> Result<()> {
    let now = db::now();
    let tx = db::transaction(c, "llm::apply_reply")?;
    let tree = db::Tree::load(&tx)?;
    if let Some((pack_id, p)) = pack {
        let mut tags: Vec<String> = p.tags.iter().filter_map(|t| hoard_core::normalize_tag(t)).collect();
        // What the pack's own files said (a Megascans JSON) stays: its tags alongside the AI's, its description
        // instead of the AI's.
        let file_tags: Option<String> = tx
            .prepare_cached("SELECT file_tags FROM packs WHERE id = ?1")?
            .query_row([pack_id], |r| r.get(0))
            .optional()?
            .flatten();
        for t in file_tags.as_deref().and_then(|t| serde_json::from_str::<Vec<String>>(t).ok()).unwrap_or_default() {
            if !tags.contains(&t) {
                tags.push(t);
            }
        }
        tx.prepare_cached(
            "UPDATE packs SET description = CASE WHEN file_tags IS NOT NULL AND description IS NOT NULL
                                                 THEN description ELSE COALESCE(?2, description) END,
                              tags = ?3
             WHERE id = ?1",
        )?
        .execute(params![
            pack_id,
            p.description.or(p.title.map(|t| format!("{t}."))),
            serde_json::to_string(&tags)?
        ])?;
    }
    for a in assets {
        let Some(members) = targets.get(a.i) else { continue };
        let category = a.category.filter(|c| CATEGORIES.contains(&c.as_str()));
        let description =
            a.description.map(|d| d.trim().chars().take(800).collect::<String>()).filter(|d| !d.is_empty());
        let name = a.name.map(|n| n.chars().take(120).collect::<String>());
        let mut tags: Vec<String> = a.tags.iter().take(12).filter_map(|t| hoard_core::normalize_tag(t)).collect();
        narrowest(&mut tags, &tree);
        for (n, (id, human_edited)) in members.iter().enumerate() {
            if !human_edited {
                // Category: only take the LLM's answer if it's at least as specific as what we have,
                // so "sfx/footsteps" from the filename doesn't get flattened to "sfx".
                // Names go to the representative only: variants keep their own (numbered) names.
                tx.prepare_cached(
                    "UPDATE assets SET name = COALESCE(?2, name),
                            category = CASE
                                WHEN ?3 IS NULL THEN category
                                WHEN category IS NULL OR instr(category, '/') = 0 OR instr(?3, '/') > 0 THEN ?3
                                ELSE category END,
                            updated_at = ?4
                     WHERE id = ?1",
                )?
                .execute(params![id, name.as_ref().filter(|_| n == 0), category, now])?;
            }
            // The AI's description has its own field, so it stays current even after a person edits the asset.
            if description.is_some() {
                tx.prepare_cached("UPDATE assets SET ai_description = ?2, updated_at = ?3 WHERE id = ?1")?
                    .execute(params![id, description, now])?;
            }
            for t in &tags {
                db::upsert_tag(&tx, id, t, TagSource::Ai, LLM_CONFIDENCE)?;
            }
            db::reindex_asset(&tx, id)?;
        }
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_model_lists_from_the_usual_services() {
        let openrouter = json!({ "data": [
            { "id": "z/text", "name": "Z Text", "architecture": { "input_modalities": ["text"] } },
            { "id": "a/vision", "name": "A Vision", "architecture": { "input_modalities": ["text", "image"] } },
        ]});
        let m = parse_models(&openrouter);
        assert_eq!(m.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["a/vision", "z/text"]);
        assert_eq!(m[0].vision, Some(true));
        assert_eq!(m[1].vision, Some(false));
        assert_eq!(m[0].name.as_deref(), Some("A Vision"));

        let gemini = json!({ "data": [{ "id": "models/gemini-2.5-flash", "object": "model" }] });
        assert_eq!(parse_models(&gemini)[0].id, "gemini-2.5-flash");

        let anthropic = json!({ "data": [{ "id": "claude-x", "display_name": "Claude X" }] });
        assert_eq!(parse_models(&anthropic)[0].name.as_deref(), Some("Claude X"));

        let ollama = json!({ "models": [{ "name": "qwen3:8b" }] });
        let m = parse_models(&ollama);
        assert_eq!((m[0].id.as_str(), m[0].name.as_deref(), m[0].vision), ("qwen3:8b", None, None));
    }

    #[test]
    fn parses_fenced_json() {
        let r = parse_reply("Sure!\n```json\n{\"pack\": null, \"assets\": [{\"i\": 0, \"tags\": [\"Grass\"]}]}\n```")
            .unwrap();
        assert_eq!(r.assets.len(), 1);
        assert_eq!(r.assets[0].tags, ["Grass"]);
    }

    #[test]
    fn the_tagger_is_shown_the_tag_tree_and_keeps_the_narrowest_tags() {
        let pairs: Vec<(String, String)> = [("car", "vehicle"), ("sedan", "car"), ("sedan", "red")]
            .map(|(t, p)| (t.to_owned(), p.to_owned()))
            .to_vec();
        let lines = tag_tree_lines(&pairs);
        assert_eq!(lines, "- car: vehicle\n- sedan: car, red\n");
        assert!(
            system_prompt(&lines)
                .ends_with("Tag tree (a tag: what it goes under):\n- car: vehicle\n- sedan: car, red\n")
        );
        assert!(system_prompt("").ends_with("otherwise null.\n"));

        let mut tags = ["vehicle", "sedan", "blue", "car"].map(str::to_owned).to_vec();
        narrowest(&mut tags, &db::Tree::of(&pairs));
        assert_eq!(tags, ["sedan", "blue"]);
    }
}
