//! How much of an image was fetched.

use std::collections::HashMap;

use ::microsandbox::sandbox::{PullProgress, PullProgressHandle};

use crate::core::application::preparation_progress_service::PreparationProgressService;
use crate::core::domain::preparation_step_enum::PreparationStepEnum;

/// Passes the news on until the image is there.
pub(crate) async fn report(
    mut news: PullProgressHandle,
    progress: &dyn PreparationProgressService,
) {
    let mut image = ImageProgress::default();
    while let Some(event) = news.recv().await {
        if let Some((bytes, total)) = image.hear(&event) {
            progress.fetched(PreparationStepEnum::PythonImage, bytes, total);
        }
    }
}

/// The bytes of all layers together.
#[derive(Debug, Default)]
struct ImageProgress {
    total: Option<u64>,
    layers: HashMap<usize, u64>,
}

impl ImageProgress {
    /// Takes the news and gives the bytes so far, and of how many, when they changed.
    fn hear(&mut self, news: &PullProgress) -> Option<(u64, Option<u64>)> {
        if let PullProgress::Resolved {
            total_download_bytes,
            ..
        } = news
        {
            self.total = *total_download_bytes;
        }
        if let PullProgress::LayerDownloadProgress {
            layer_index,
            downloaded_bytes,
            ..
        } = news
        {
            self.layers.insert(*layer_index, *downloaded_bytes);
            return Some((self.layers.values().sum(), self.total));
        }
        None
    }
}

#[cfg(test)]
#[path = "image_progress_test.rs"]
mod image_progress_test;
