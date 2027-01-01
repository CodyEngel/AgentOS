# AgentOS

An open source agentic operating system to keep the chaos contained and managed.

AgentOS will be a self-hosted place to run companies and projects with AI agents. Agents will work with it through an MCP server and a CLI, and people will follow along in a web dashboard and a desktop app. It starts with project management.

**Status:** this is the project skeleton. The crates and checks are in place, but there is nothing to run yet.

## Build it

You need [rustup](https://rustup.rs), [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and [OpenSpec](https://github.com/Fission-AI/OpenSpec), which also installs [without Node](https://github.com/Fission-AI/OpenSpec/releases/tag/v2.4.1). rustup installs the right Rust version by itself.

```sh
cargo install --locked cargo-deny
npm install -g @fission-ai/openspec@2.4.1
cargo xtask check
```

`cargo xtask check` runs every check that CI runs.

## Find your way around

- [Architecture](docs/architecture.md): the crates and how they fit together
- [Specs](openspec/specs) and [decisions](openspec/adrs): what AgentOS must do, and why it is built this way
- [AGENTS.md](AGENTS.md): how to make a change, for agents and people

## License

[GPL-3.0-only](LICENSE). The files in `.agents/skills` and `openspec/schemas` come from OpenSpec, under its [MIT license](openspec/schemas/agentos/LICENSE).
