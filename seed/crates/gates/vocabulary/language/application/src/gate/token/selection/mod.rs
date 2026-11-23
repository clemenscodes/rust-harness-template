use crate::gate::Errors;
use crate::gate::token::{TokenReport, TokenScope};
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
use stack_domain_driven_design_core::query::Query;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TokenSelection {
    paths: Vec<PathBuf>,
    token_scope: TokenScope,
}

impl Layer for TokenSelection {
    type Layer = ApplicationLayer;
}

impl Query for TokenSelection {
    type Output = Result<TokenReport, Errors>;
}

impl TokenSelection {
    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }

    pub fn token_scope(&self) -> TokenScope {
        self.token_scope
    }
}

impl From<(Vec<PathBuf>, TokenScope)> for TokenSelection {
    fn from((paths, token_scope): (Vec<PathBuf>, TokenScope)) -> Self {
        Self { paths, token_scope }
    }
}
