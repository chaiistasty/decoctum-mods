# Decoctum Mods

Two small Rust mods I made for [Decoctum](https://chaiistasty.online/decoctum). Both run on the client and leave the server alone.

| Mod | What changes |
| --- | --- |
| [Inventory Care](inventory-care/) | Shows how many uses your tool or armor has left as it approaches its breaking point. |
| [Advancement Notices](advancement-notices/) | Queues timed plaques for new advancements, with a challenges-only mode. |

### Install

Download one or both **.hnmod** files from [Releases](https://github.com/chaiistasty/decoctum-mods/releases). They are source archives. Read the Rust mixins before building them with a launcher. Native code runs with the permissions of your user account.

Use an isolated Decoctum instance with **Horizon 26.3**, native API 411, and the revisions in [engine.json](engine.json). Open **Edit → Mods**, install the file and select **Build with enabled mods**. Start a disposable world and check **Options → Mods**. Native hooks are specific to the pinned revision. Fabric and Forge use a different format.

### Build from source

Rust 2024 edition and Python 3.11+ are enough for the logic tests and packaging. No game files are needed for these steps.

```sh
cargo test --locked --offline
python3 -m unittest -v
python3 package_mods.py
```

Each folder has a Rust module with its own tests and a mixin manifest that connects it to Horizon. The packager checks both revisions, versions, IDs and source files before writing `dist/*.hnmod` and `dist/SHA256SUMS`. The tests exercise the queue, settings, thresholds and archive contents. Rendering and actual hook injection require a game build.

[Contributing](CONTRIBUTING.md) · [MIT](LICENSE) · Independent project, unaffiliated with Mojang, Microsoft or the Horizon project.
