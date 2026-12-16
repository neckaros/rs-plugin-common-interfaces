//! The sites gallery-dl can read, as the Redseat server lists them
//! (`GET /plugins/gallerydl/sites`). The server runs gallery-dl for the sites an
//! admin adds: each added site is a plugin (path `gallery-dl:{category}`), so it is
//! enabled per library, gets a credential, and finds and follows people like any
//! other lookup plugin.

use serde::{Deserialize, Serialize};

/// A site gallery-dl can read, an entry of the server's list of gallery-dl sites
/// (`GET /plugins/gallerydl/sites`), made from gallery-dl's list of supported sites.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct GalleryDlSite {
    /// gallery-dl's name for the site (its extractor category, e.g. `twitter`,
    /// `bluesky`), the end of the plugin path `gallery-dl:{category}`. A person's
    /// social link goes to the site whose category is the link's platform.
    pub category: String,
    /// The site's name, to show (e.g. `Twitter`).
    pub name: String,
    /// The site's root URLs (e.g. `https://x.com/` and `https://twitter.com/`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    /// What gallery-dl reads on the site: the kinds of pages, each with an example URL.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<GalleryDlCapability>,
    /// The credential the site takes.
    #[serde(default)]
    pub login: GalleryDlLogin,
    /// Where the user learns how to get the credential (a link to gallery-dl's
    /// documentation) or what to do, when the site takes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_help: Option<String>,
    /// The id of the plugin made when an admin added the site; absent while it is not
    /// added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
}

/// A kind of page gallery-dl reads on a site.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct GalleryDlCapability {
    /// What the page is, as gallery-dl names it (e.g. `User Profiles`, `Posts`).
    pub label: String,
    /// An example URL of the page, with upper-case words or `12345` where its parts
    /// go (e.g. `https://x.com/USER`, `https://bsky.app/profile/HANDLE`).
    pub example: String,
}

/// The credential a gallery-dl site takes, from gallery-dl's list of supported sites.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum GalleryDlLogin {
    /// None: the site is read without signing in.
    #[default]
    None,
    /// The cookies of a browser signed in to the site (a cookies credential).
    Cookies,
    /// A username and password, optional: without them the site shows less.
    Login,
    /// A username and password, required to read the site.
    LoginRequired,
    /// An API key of the user's account on the site.
    ApiKey,
    /// An OAuth token of the user's account, got through the site's sign-in page.
    #[serde(rename = "oauth")]
    OAuth,
}
