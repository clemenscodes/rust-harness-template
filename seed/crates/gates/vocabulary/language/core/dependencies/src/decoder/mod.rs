mod error;

pub use error::DecoderError;

use crate::manifest::{Manifest, ManifestText};
use stack_domain_driven_design_core::port::DrivenPort;

pub trait Decoder: DrivenPort {
    fn try_decode_manifest(&self, manifest_text: &ManifestText) -> Result<Manifest, DecoderError>;
}
