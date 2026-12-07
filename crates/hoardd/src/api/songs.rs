//! Songs: music in several files as one asset (see [`crate::songs`]), put right by hand.

use crate::auth::Who;
use crate::error::{ApiResult, AppError};
use crate::i18n::tr;
use crate::songs::{Change, Part, Refused, SECTION_NAMES};
use crate::{AppState, db};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use hoard_core::Asset;
use serde::Deserialize;

/// Files to make one song of.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct GroupBody {
    /// Sounds of one pack, songs among them: the first song listed is the one the rest go into.
    assets: Vec<String>,
    /// What to call it, if not by its files' title.
    #[serde(default)]
    name: Option<String>,
}

/// What one part of a song is. What's left out is cleared.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct PartBody {
    /// The part's asset id.
    asset: String,
    /// `intro`, `loop`, `part`, `transition`, `ending`, `outro` or `stinger`; none for the whole song.
    #[serde(default)]
    section: Option<String>,
    /// Which of several.
    #[serde(default)]
    number: Option<u32>,
    /// What sets it apart from the song as it is: `instrumental`, `short`, `high`.
    #[serde(default)]
    version: Option<String>,
    /// The instruments it has, when it's one layer of the mix: `drums`.
    #[serde(default)]
    layer: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct PartsBody {
    parts: Vec<PartBody>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct ApartBody {
    /// Sounds, or songs to take apart.
    assets: Vec<String>,
}

const MAX_ASSETS: usize = 1000;

/// A text as it's kept, tidied; none when it's empty.
fn tidy(text: Option<String>, max: usize) -> Option<String> {
    text.map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect::<String>())
        .filter(|t| !t.is_empty())
}

impl From<Refused> for AppError {
    fn from(r: Refused) -> Self {
        match r {
            Refused::NoAsset(id) => AppError::not_found(tr!("error-asset-not-found", id = id)),
            Refused::NoSong(id) => AppError::not_found(tr!("error-song-not-found", id = id)),
            Refused::NotAPart(id) => AppError::bad_request(tr!("error-song-not-a-part", id = id)),
            Refused::TwoPacks => AppError::bad_request(tr!("error-song-two-packs")),
            Refused::TooFew => AppError::bad_request(tr!("error-song-too-few")),
        }
    }
}

/// Make a change, and give back the song that came of it.
async fn changed(state: &AppState, who: &Who, change: Change) -> ApiResult<Option<Asset>> {
    let actor = db::Actor::of(who);
    let (st, rt) = (std::sync::Arc::clone(state), tokio::runtime::Handle::current());
    let song = db::call(&state.pool, move |c| {
        Ok(match crate::songs::change(&st.blobs, &rt, c, actor.who.as_deref(), change)? {
            Ok(Some(id)) => Ok(db::get_asset(c, &id)?),
            Ok(None) => Ok(None),
            Err(r) => Err(r),
        })
    })
    .await?;
    // What's new to compare was queued.
    state.wake.notify_one();
    Ok(song?)
}

pub(super) async fn group(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Json(body): Json<GroupBody>,
) -> ApiResult<Json<Asset>> {
    if body.assets.len() > MAX_ASSETS {
        return Err(AppError::bad_request(tr!("error-too-many-assets")));
    }
    let change = Change::Group { assets: body.assets, name: tidy(body.name, 200) };
    changed(&state, &who, change).await?.map(Json).ok_or_else(|| AppError::bad_request(tr!("error-song-too-few")))
}

pub(super) async fn change_parts(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Path(id): Path<String>,
    Json(body): Json<PartsBody>,
) -> ApiResult<Json<Asset>> {
    let mut parts = Vec::with_capacity(body.parts.len());
    for p in body.parts {
        let section = tidy(p.section, 20);
        if let Some(s) = section.as_deref().filter(|s| !SECTION_NAMES.contains(s)) {
            let sections = SECTION_NAMES.join(", ");
            return Err(AppError::bad_request(tr!("error-song-section", section = s, sections = sections)));
        }
        let part = Part { section, number: p.number, version: tidy(p.version, 60), layer: tidy(p.layer, 60) };
        parts.push((p.asset, part));
    }
    let change = Change::Parts { song: id.clone(), parts };
    changed(&state, &who, change)
        .await?
        .map(Json)
        .ok_or_else(|| AppError::not_found(tr!("error-song-not-found", id = id)))
}

pub(super) async fn apart(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Json(body): Json<ApartBody>,
) -> ApiResult<StatusCode> {
    if body.assets.len() > MAX_ASSETS {
        return Err(AppError::bad_request(tr!("error-too-many-assets")));
    }
    if !body.assets.is_empty() {
        changed(&state, &who, Change::Apart(body.assets)).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
