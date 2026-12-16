use serde::{Deserialize, Serialize};

use super::ElementAction;
use crate::request::{RsProcessingStatus, RsRequest};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsRequestProcessing {
    pub id: String,
    pub processing_id: String,
    pub plugin_id: String,
    pub progress: u32,
    pub status: RsProcessingStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// UTC timestamp (milliseconds) for estimated completion
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_ref: Option<String>,
    /// The original RsRequest used to create this processing task
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_request: Option<RsRequest>,
    pub modified: i64,
    pub added: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsRequestProcessingForInsert {
    pub id: String,
    pub processing_id: String,
    pub plugin_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_ref: Option<String>,
    /// The original RsRequest used to create this processing task
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_request: Option<RsRequest>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct RsRequestProcessingForUpdate {
    pub progress: Option<u32>,
    pub status: Option<RsProcessingStatus>,
    pub error: Option<String>,
    pub eta: Option<i64>,
}

/// SSE message for request processing events
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RequestProcessingMessage {
    pub library: String,
    pub processings: Vec<RequestProcessingWithAction>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RequestProcessingWithAction {
    pub action: ElementAction,
    pub processing: RsRequestProcessing,
}

/// Whether a media can be read now: the answer of
/// `GET /libraries/{id}/medias/{media}/readiness`, and the body of the `409` a read of
/// a media that isn't ready answers. Only a virtual library's media (a stored link) can
/// be other than ready. Asking starts nothing.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum MediaReadiness {
    Ready,
    /// A service must fetch it first. Prepare sends `request` (it names its plugin) to
    /// `POST /libraries/{id}/plugins/requests/add` with the media as `mediaRef`.
    RequireAdd {
        request: RsRequest,
    },
    /// A person must act first: `request.require_user` says what to do.
    RequireUser {
        request: RsRequest,
    },
    /// Being prepared (Prepare was chosen): the add's progress, updated by the
    /// `request_processing` events; deleted once the media is ready.
    Preparing {
        processing: RsRequestProcessing,
    },
}
