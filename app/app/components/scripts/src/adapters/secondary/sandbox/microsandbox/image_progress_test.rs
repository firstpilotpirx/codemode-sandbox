//! Unit tests of the image's progress.

use ::microsandbox::sandbox::PullProgress;

use super::ImageProgress;

fn layer(layer_index: usize, downloaded_bytes: u64) -> PullProgress {
    PullProgress::LayerDownloadProgress {
        layer_index,
        digest: "sha256:1".into(),
        downloaded_bytes,
        total_bytes: None,
    }
}

#[test]
fn the_layers_are_added_up_and_the_total_is_known() {
    let mut progress = ImageProgress::default();
    let resolved = PullProgress::Resolved {
        reference: "python".into(),
        manifest_digest: "sha256:1".into(),
        layer_count: 2,
        total_download_bytes: Some(50),
    };

    let heard =
        [resolved, layer(0, 10), layer(1, 5), layer(0, 20)].map(|news| progress.hear(&news));

    let of_all = Some(50);
    assert_eq!(
        heard,
        [
            None,
            Some((10, of_all)),
            Some((15, of_all)),
            Some((25, of_all))
        ]
    );
}
