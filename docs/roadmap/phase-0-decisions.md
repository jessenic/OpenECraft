# Phase 0: Decisions

The architecture decision records (ADRs) and decisions that must be signed off before the foundations are built. Every open question is walked through in [decisions.md](decisions.md).

Back to the [roadmap](README.md). Item numbers are stable: rows of the reference link to them.

| # | Item | Needs | Size | Done when |
| --- | --- | --- | --- | --- |
| <a id="0-1"></a>0.1 | ADR: ObjectIds beneath the device tags and names | – | S | ADR merged in docs/adr/ and signed off by the maintainer. |
| <a id="0-2"></a>0.2 | ADR: operations as the only write path | – | S | ADR merged in docs/adr/ and signed off by the maintainer. |
| <a id="0-3"></a>0.3 | ADR: project folder, `.oecdb` database and `ProjectStore` (the database part superseded by [0.18](#0-18)) | – | S | ADR merged in docs/adr/ and signed off by the maintainer. |
| <a id="0-4"></a>0.4 | ADR: incremental analysis off the UI thread | – | S | ADR merged in docs/adr/ and signed off by the maintainer. |
| <a id="0-5"></a>0.5 | ADR: schema registry with custom properties | – | S | ADR merged in docs/adr/ and signed off by the maintainer. |
| <a id="0-6"></a>0.6 | Decide: file format 3 for ObjectIds | 0.1 | S | Decision recorded in decisions.md and signed off by the maintainer. |
| <a id="0-7"></a>0.7 | Decide: how long a release is supported | – | S | Decision recorded in decisions.md and signed off by the maintainer. |
| <a id="0-8"></a>0.8 | Decide: browser storage, OPFS or IndexedDB | 0.3 | S | Decision recorded in decisions.md and signed off by the maintainer. |
| <a id="0-9"></a>0.9 | Decide: server-ordered co-authoring for teams, local files as the default | – | S | Decision recorded in decisions.md and signed off by the maintainer. |
| <a id="0-10"></a>0.10 | Decide: how content contributions are governed | – | S | Decision recorded in decisions.md and signed off by the maintainer. |
| <a id="0-11"></a>0.11 | Obtain EPLAN sample project exports (IEC and NFPA, with terminals, cables, PLC, macros) | – | S | The exports are in the test fixtures with their licence noted, and the maintainer has confirmed they may be used. |
| <a id="0-12"></a>0.12 | Design the benchmark projects (500, 2,000 and 5,000 pages; 2,000 pages with 80,000 devices is the typical size) | – | S | A generator script produces the three projects reproducibly and the maintainer has signed off their content. |
| <a id="0-13"></a>0.13 | ADR: standards: library items as JSON files with a hidden UUIDv7 and a key (structured item number, or name for macros), resolved through the project's ordered list of standards | – | S | ADR merged in docs/adr/ and signed off by the maintainer. |
| <a id="0-14"></a>0.14 | ADR: the format language of block properties | – | S | ADR merged in docs/adr/ and signed off by the maintainer. |
| <a id="0-15"></a>0.15 | ADR: collaboration on network shares, with one app hosting the session and the others as guests | 0.9 | S | ADR merged in docs/adr/ and signed off by the maintainer. |
| <a id="0-16"></a>0.16 | Publish the target architecture for public comment and settle its open questions | – | S | Every question of open-questions.md is answered in decisions.md or moved to a dated follow-up, and the maintainer has signed off. |
| <a id="0-17"></a>0.17 | Decide: whether JSON projects stay a writable store beside `.oecdb`, and with which features | 0.3, 0.16 | S | Decision recorded in decisions.md after the contributors on nilres/OpenECraft#362 have answered, and signed off by the maintainer. |
| <a id="0-18"></a>0.18 | ADR: JSON files as the one project store, with the database features built on files | 0.17 | S | ADR merged in docs/adr/ and signed off by the maintainer. |
| <a id="0-19"></a>0.19 | ADR: object locks held by the one writer in shared sessions | 0.15, 0.18 | S | ADR merged in docs/adr/ and signed off by the maintainer. |

**Done when** the maintainer has signed off the ADRs and decisions.
