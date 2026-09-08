//! Data model for `profile.toml` — everything the README says lives here.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Profile {
    pub identity: Identity,
    #[serde(default)]
    pub socials: Vec<Social>,
    #[serde(default)]
    pub sections: Vec<Section>,
    #[serde(default)]
    pub stack: Stack,
    #[serde(default)]
    pub stats: Stats,
    pub support: Support,
    pub education: Education,
    pub footer: Footer,
}

#[derive(Debug, Deserialize)]
pub struct Identity {
    pub name: String,
    /// Bold line directly under the name.
    pub tagline: String,
    pub location: String,
    pub website: String,
    /// Rendered in italics; the "why I do this" line.
    pub bio: String,
    /// GitHub handle, used to build every stats and star badge.
    pub github: String,
}

#[derive(Debug, Deserialize)]
pub struct Social {
    pub label: String,
    pub url: String,
    /// Hex color without the leading `#`.
    pub color: String,
    /// simple-icons slug, e.g. `devdotto`.
    pub logo: String,
    /// Renders a live member count instead of a static label.
    #[serde(default)]
    pub discord_server_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Section {
    pub title: String,
    #[serde(default)]
    pub blurb: Option<String>,
    #[serde(default)]
    pub projects: Vec<Project>,
    /// Free-form markdown appended after the table.
    #[serde(default)]
    pub outro: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Project {
    /// Repository name; combined with `identity.github` unless `owner` is set.
    pub repo: String,
    #[serde(default)]
    pub owner: Option<String>,
    pub description: String,
}

impl Project {
    pub fn slug(&self, default_owner: &str) -> String {
        format!(
            "{}/{}",
            self.owner.as_deref().unwrap_or(default_owner),
            self.repo
        )
    }
}

#[derive(Debug, Default, Deserialize)]
pub struct Stack {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub items: Vec<Tech>,
}

#[derive(Debug, Deserialize)]
pub struct Tech {
    pub name: String,
    pub color: String,
    pub logo: String,
    /// `white` unless the badge color is light enough to need `black`.
    #[serde(default = "default_logo_color")]
    pub logo_color: String,
}

fn default_logo_color() -> String {
    "white".to_string()
}

#[derive(Debug, Default, Deserialize)]
pub struct Stats {
    #[serde(default)]
    pub title: String,
    /// Shared card theme, e.g. `radical`.
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub cards: Vec<StatCard>,
}

#[derive(Debug, Deserialize)]
pub struct StatCard {
    /// Full URL with `{user}` and `{theme}` placeholders.
    pub url: String,
    pub alt: String,
    #[serde(default = "default_card_height")]
    pub height: u32,
    /// Start a new centered line before this card.
    #[serde(default)]
    pub break_before: bool,
}

fn default_card_height() -> u32 {
    165
}

#[derive(Debug, Deserialize)]
pub struct Support {
    pub title: String,
    pub blurb: String,
    #[serde(default)]
    pub badges: Vec<Social>,
    #[serde(default)]
    pub links: Vec<Link>,
}

#[derive(Debug, Deserialize)]
pub struct Link {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct Education {
    pub summary: String,
    pub degrees_heading: String,
    #[serde(default)]
    pub degrees: Vec<Degree>,
    pub certifications_heading: String,
    #[serde(default)]
    pub certifications: Vec<Certification>,
}

#[derive(Debug, Deserialize)]
pub struct Degree {
    pub credential: String,
    pub completed: String,
}

#[derive(Debug, Deserialize)]
pub struct Certification {
    pub name: String,
    pub badge_image: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct Footer {
    pub closing: String,
    #[serde(default)]
    pub image: Option<FooterImage>,
}

#[derive(Debug, Deserialize)]
pub struct FooterImage {
    pub url: String,
    pub alt: String,
    pub width: u32,
}
