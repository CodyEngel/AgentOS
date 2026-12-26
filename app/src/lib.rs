//! The ports that AgentOS needs from its host, such as storage, jobs, files,
//! secrets, the clock and outbound HTTP, and the interface that a module
//! implements to declare its operations, events, pages and search source.
//!
//! Ports are traits here and are implemented in `adapters/`. This crate must
//! compile to WebAssembly.
