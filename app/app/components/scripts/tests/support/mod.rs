//! What the tests of the agent's entry share.

mod fake_host;
mod fake_mac;
pub(crate) mod test_agent;

pub(crate) use fake_host::{FakeHost, FakeScript, locked};
pub(crate) use test_agent::{TestAgent, ToolAnswer};
