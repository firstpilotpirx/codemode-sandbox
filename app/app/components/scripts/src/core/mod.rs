//! The rules, free of files, processes and networks.

pub(crate) mod application;
pub(crate) mod domain;

#[cfg(test)]
#[path = "mod_test.rs"]
pub(crate) mod mod_test;
