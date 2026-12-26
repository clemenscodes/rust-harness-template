mod error;

pub use error::SpawnerError;

use crate::Completion;
use crate::Invocation;
use stack_domain_driven_design_core::port::DrivenPort;

pub trait Spawner: DrivenPort {
    fn try_spawn_invocation(&self, invocation: &Invocation) -> Result<Completion, SpawnerError>;
}
