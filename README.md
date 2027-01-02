# WeForge Commons

WeForge develops in many Radicle repositories, and some of its decisions bind
more than one of them. WeForge Commons, the public repository weforge-commons,
is where those decisions are recorded.
It holds the decision records that bind more than one repository, the list of
the repositories that belong to the ecosystem, the conventions a contributor
follows, and the instructions by which a feature is designed from here. It is
read by anyone reading or contributing to a member, by the operator, who runs
WeForge, and by the operator's agents working in any member. To learn how to
file an issue or send a patch, read [CONTRIBUTING.md](CONTRIBUTING.md); to read
a decision, start from the index below or the records in
[docs/adr/](docs/adr/).

Clone the repository with `rad clone rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, or
read it at
<https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY>.
Anyone may propose a decision, or a change to one, by opening an issue or a
patch here; the repository's delegates accept it.
[ADR 0006](docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md)
records why the record is public.

## Source

This repository's source is on Radicle, at
`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`; read it at
<https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY>,
or clone it without credentials from
<https://seed.weforge.build/z4AwmzGV2fgzyck7sCvy8cwNqeJpY.git>. GitHub holds a
read-only mirror of its main branch and tags. GitHub is not the forge this
repository is developed with: it takes no issues or pull requests. Propose a
change, or report a problem, with a patch or an issue on Radicle.
[ADR 0036](docs/adr/0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md)
records the rule.

## Members

A member is a Radicle repository WeForge's delegates own in which agents do
development work under the ecosystem's rules. That rule, not this list,
decides membership; the list records its answers. A repository joins in the
feature that creates it: the same work adds it here and puts in its
`AGENTS.md` the sentence that points its sessions to this repository and a
`## Branches` card that says how work is saved there, as
[ADR 0054](docs/adr/0054-work-is-saved-on-main-of-its-canonical-home-or-in-an-open-proposal-there-and-each-member-s-branches-card-says-how.md)
decides.

| Repository | Role | Visibility | RID |
| --- | --- | --- | --- |
| weforge-hub, formerly weforge | The `weforge` command and the seed's programs | public | `rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr` |
| weforge-infra | Declared hosts | private | `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3` |
| weforge-method | Development methodologies | public | `rad:z2LuffJQq988nTwt4xePkdaD8kpYE` |
| weforge-docket, formerly docket | The nightly issue loop | public | `rad:z4De6Hp2tRvKbzFq85uyybQucNnii` |
| weforge-explorer | weforge.build and the Explorer | public | `rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy` |
| gazette-works | The newspaper's works | public | `rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW` |
| gazette-craft | The craft of Gazette's newsroom | public | `rad:zHJVYL5q3WW7umfLXAab65pLEB5a` |
| weforge-internal | The private work of running WeForge | private | `rad:z3dAKigw9d31yebBYECBqDH7nDHEc` |
| weforge-commons, formerly weforge-ecosystem | This repository | public | `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY` |
| pentaxis93-city, formerly weforge | The operator's city, from which WeForge is run | public | `rad:zBHqhkM1cFioJbwsVithywp6wLVx` |

## Not members

These repositories are related to WeForge but fall outside the rule, each for
the reason given.

| Repository | Role | RID |
| --- | --- | --- |
| gazette | The record Gazette's key writes: a product, not a repository agents develop in | `rad:z39t2QoozxYt6GFTXXZQFDyT2P6xE` |
| pentaxis93-nix-config | The Nix configuration of the operator's machines: the operator's own repository, not WeForge's | `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s` |
| vane | Not a Radicle repository yet; it joins the members when it becomes one | none yet |

## Retired

Retired repositories are not members. Each keeps its history and names the
repository that replaced it.

| Repository | Retired | Replaced by | RID |
| --- | --- | --- | --- |
| weforge-weforge-ops, formerly weforge-ops | 2026-10-22 | weforge-infra | `rad:z3ndq6bqb61mu7hUwfwFjZDZNJEJb` |
| weforge-v2-attic, formerly weforge, the earlier private repository | 2026-10-01 | weforge-hub (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`) | `rad:z3fE3U8LRdvp5L7T6Kt6Ai4JBiMc2` |
| weforge-work-attic, formerly weforge-work | 2026-10-27 | weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) | `rad:z5FC16HK8tZVyRCmuugFxsAwsUiU` |
| weforge-speckit-weforge-attic, formerly weforge-speckit-weforge | 2026-10-28 | weforge-method | `rad:z4RxmYmq46bwrPmXYMhtMxAx4e8QB` |
| weforge-commons-attic, formerly weforge-commons | 2026-10-28 | weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) | `rad:z6k5SHCkrAeE5ZMJiURaLvBkEN3c` |

## Deleted

Two retired repositories held nothing worth keeping and were deleted from
every node on 2026-10-29. Their RIDs, which older records name, no longer
resolve.

| Repository | Was | RID |
| --- | --- | --- |
| weforge-gylf-ops | Host configuration for Gylf, which was never built | `rad:z4MBxjeHjABR2Zi8DYiMMyKua5BnS` |
| weforge-proposals | WeForge Enhancement Proposals, of which none was accepted | `rad:z4W72hnr2d1xZ7k1cN7RGWYywep9k` |

## Decisions

The table lists every record in [docs/adr/](docs/adr/), newest first; each
title states the decision, and the status says whether the record still binds.

| ADR | Title | Status |
| --- | --- | --- |
| [0063](docs/adr/0063-one-thing-has-one-name.md) | One thing has one name | Accepted |
| [0062](docs/adr/0062-a-delivery-s-report-is-the-account-in-its-proposal.md) | A delivery's report is the account in its proposal | Accepted |
| [0061](docs/adr/0061-the-city-does-not-publish-its-planning-store.md) | The city does not publish its planning store | Accepted |
| [0060](docs/adr/0060-a-project-s-issues-are-worked-through-the-forge-contract.md) | A project's issues are worked through the forge contract | Accepted |
| [0059](docs/adr/0059-no-release-of-the-factory-is-planned-for-others-to-install.md) | No release of the factory is planned for others to install | Accepted |
| [0058](docs/adr/0058-weforge-is-the-operator-s-one-private-city-and-hosts-no-factory-for-anyone-else.md) | WeForge is the operator's one private city, and hosts no factory for anyone else | Accepted |
| [0057](docs/adr/0057-babbie-is-weforge-s-hosting-and-no-second-city-is-stood-up.md) | Babbie is WeForge's hosting, and no second city is stood up | Accepted |
| [0056](docs/adr/0056-the-weforge-command-stays-in-the-hub-s-repository.md) | The weforge command stays in the Hub's repository | Accepted |
| [0055](docs/adr/0055-a-change-s-spec-and-plan-go-when-its-epic-closes-and-its-evidence-stays.md) | A change's spec and plan go when its epic closes, and its evidence stays | Accepted |
| [0054](docs/adr/0054-work-is-saved-on-main-of-its-canonical-home-or-in-an-open-proposal-there-and-each-member-s-branches-card-says-how.md) | Work is saved on main of its canonical home or in an open proposal there, and each member's Branches card says how | Accepted |
| [0053](docs/adr/0053-what-the-city-puts-to-the-operator-holds-whenever-it-is-read.md) | What the city puts to the operator holds whenever it is read | Accepted |
| [0052](docs/adr/0052-a-project-may-place-its-own-check-before-everything-its-city-writes-to-github-in-a-sender-that-alone-can-write.md) | A project may place its own check before everything its city writes to GitHub, in a sender that alone can write | Proposed |
| [0051](docs/adr/0051-a-question-of-the-mayor-s-is-answered-by-whoever-can-see-its-truth-best.md) | A question of the Mayor's is answered by whoever can see its truth best | Accepted |
| [0050](docs/adr/0050-a-session-runs-on-the-harness-its-city-names-and-the-factory-reaches-each-harness-through-the-harness-contract.md) | A session runs on the harness its city names, and the factory reaches each harness through the harness contract | Proposed |
| [0049](docs/adr/0049-the-weforge-command-moves-into-the-factory-s-repository-ahead-of-its-first-run.md) | The weforge command moves into the factory's repository ahead of its first run | Superseded |
| [0048](docs/adr/0048-pentaxis93-city-takes-the-mit-license-and-gazette-works-names-pentaxis93-as-its-copyright-holder.md) | pentaxis93-city takes the MIT License, and gazette-works names pentaxis93 as its copyright holder | Accepted |
| [0047](docs/adr/0047-the-weforge-ecosystem-has-no-front-door-and-weforge-does-not-aim-at-mass-adoption.md) | The WeForge ecosystem has no front door, and WeForge does not aim at mass adoption | Accepted |
| [0046](docs/adr/0046-a-factory-reaches-each-forge-through-an-adapter-and-the-radicle-adapter-builds-to-the-weforge-ecosystem-alone.md) | A factory reaches each forge through an adapter, and the Radicle adapter builds to the WeForge ecosystem alone | Accepted |
| [0045](docs/adr/0045-weforge-hosts-a-factory-for-each-of-second-wind-s-clients-and-the-operator-s-factory-runs-on-the-same-hosting.md) | WeForge hosts a factory for each of Second Wind's clients, and the operator's factory runs on the same hosting | Superseded |
| [0044](docs/adr/0044-what-runs-is-read-from-what-runs-it.md) | What runs is read from what runs it | Accepted |
| [0043](docs/adr/0043-a-credit-gate-s-status-answer-carries-its-estimate-under-one-of-three-bases-as-the-capacity-meter-reads-it.md) | A credit gate's status answer carries its estimate under one of three bases, as the capacity meter reads it | Accepted |
| [0042](docs/adr/0042-weforge-commons-and-gazette-craft-take-the-mit-license-and-weforge-infra-takes-none-while-it-is-private.md) | weforge-commons and gazette-craft take the MIT License, and weforge-infra takes none while it is private | Accepted |
| [0041](docs/adr/0041-the-factory-signs-with-its-person-s-key-and-the-light-install-leaves-the-machine-as-it-was.md) | The factory signs with its person's key and the light install leaves the machine as it was | Proposed |
| [0040](docs/adr/0040-a-piece-of-work-is-reviewed-by-a-model-of-another-family-than-its-author-s.md) | A piece of work is reviewed by a model of another family than its author's | Accepted |
| [0039](docs/adr/0039-the-city-is-its-operator-s-and-is-named-for-them.md) | The city is its operator's and is named for them | Accepted |
| [0038](docs/adr/0038-a-hub-release-is-the-forge-s-own-release-record.md) | A Hub release is the forge's own release record | Accepted |
| [0037](docs/adr/0037-the-operator-s-public-text-is-in-american-english.md) | The operator's public text is in American English | Accepted |
| [0036](docs/adr/0036-radicle-is-weforge-s-only-source-and-github-holds-read-only-mirrors-of-its-live-repositories.md) | Radicle is WeForge's only source, and GitHub holds read-only mirrors of its live repositories | Accepted |
| [0035](docs/adr/0035-a-website-s-repository-is-named-by-its-domain.md) | A website's repository is named by its domain | Accepted |
| [0034](docs/adr/0034-a-build-ends-at-its-reviewed-proposal-where-its-owner-merges-and-the-forge-is-the-record-of-the-owner-s-verdict.md) | A build stops at its reviewed proposal where its owner merges, and the forge is the record of the owner's merge | Proposed |
| [0033](docs/adr/0033-the-factory-signs-as-itself-on-every-forge-and-on-github-it-is-an-app-its-owner-registers-and-installs.md) | The factory signs as itself on every forge, and on GitHub it is an App its owner registers and installs | Proposed |
| [0032](docs/adr/0032-nothing-is-left-behind-when-work-merges.md) | Nothing is left behind when work merges | Proposed |
| [0031](docs/adr/0031-a-released-factory-s-defaults-are-cautious-and-its-owner-sets-its-autonomy-in-the-city-s-settings-file.md) | A released factory's defaults are cautious, and its owner sets its autonomy in the city's settings file | Accepted |
| [0030](docs/adr/0030-a-feature-has-three-phases-and-ends-at-the-merge-and-a-deploy-is-its-own-work.md) | A feature has three phases and ends at the merge, and a deploy is its own work | Accepted |
| [0029](docs/adr/0029-the-unit-of-work-is-a-feature.md) | The unit of work is a feature | Accepted |
| [0028](docs/adr/0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-proposals-reach-the-operator-through-it.md) | The operator's conversation with the factory is the liaison's, and the Mayor's proposals reach the operator through it | Accepted |
| [0027](docs/adr/0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md) | A city's capacity is its subscriptions' burn, and priority orders the queue | Accepted |
| [0026](docs/adr/0026-a-change-runs-as-phase-beads-under-its-epic-and-the-store-is-built-in-layers.md) | A change runs as phase beads under its epic, and the store is built in layers | Accepted |
| [0025](docs/adr/0025-the-definition-carries-the-packs-and-is-installed-in-an-account-and-a-city-holds-only-its-owner-s-choices.md) | The definition carries the packs and is installed in an account, and a city holds only its owner's choices | Accepted |
| [0024](docs/adr/0024-weforge-s-repositories-are-arranged-by-offer-and-the-factory-is-one-repository.md) | WeForge's repositories are arranged by offer, and the factory is one repository | Accepted |
| [0023](docs/adr/0023-a-review-is-recorded-through-the-forge-contract-and-names-itself-as-the-factory-s-own.md) | A review is recorded through the forge contract, and names itself as the factory's own | Accepted |
| [0022](docs/adr/0022-on-github-the-factory-works-as-the-person-s-account-and-writes-only-to-what-that-account-owns.md) | On GitHub, the factory works as the person's account, and writes only to what that account owns | Superseded |
| [0021](docs/adr/0021-a-project-s-config-toml-names-its-forge-in-forge-and-its-hub-in-hub.md) | A project's `config.toml` names its forge in `[forge]` and its Hub in `[hub]` | Accepted |
| [0020](docs/adr/0020-a-project-names-its-forge-and-the-factory-reaches-it-through-the-forge-contract.md) | A project names its forge, and the factory reaches it through the forge contract | Accepted |
| [0019](docs/adr/0019-the-factory-s-front-door-is-a-light-install-in-the-adopter-s-own-account-and-the-box-is-its-always-on-form.md) | The factory's front door is a light install in the adopter's own account, and the box is its always-on form | Superseded |
| [0018](docs/adr/0018-the-adopter-is-the-active-pole-and-what-crosses-to-it-is-a-record-first.md) | The adopter is the active pole, and what crosses to it is a record first | Accepted |
| [0017](docs/adr/0017-the-factory-is-delivered-as-a-box-of-its-own-built-from-one-definition-weforge-owns.md) | The factory is delivered as a box of its own, built from one definition WeForge owns | Accepted |
| [0016](docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md) | A decision that needs the operator is a proposal that passes by lazy consensus | Accepted |
| [0015](docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md) | WeForge's sessions are autonomous, and the Mayor is their executive | Accepted |
| [0014](docs/adr/0014-weforge-writes-its-programs-in-rust.md) | WeForge writes its programs in Rust | Accepted |
| [0013](docs/adr/0013-weforge-s-work-runs-on-its-beads.md) | WeForge's work runs on its beads | Accepted |
| [0012](docs/adr/0012-weforge-s-work-is-planned-in-its-beads.md) | WeForge's work is planned in its beads | Accepted |
| [0011](docs/adr/0011-a-service-reports-a-repository-s-status-in-a-document-the-seed-advertises.md) | A service reports a repository's status in a document the seed advertises | Accepted |
| [0010](docs/adr/0010-a-service-file-carries-an-enabled-switch.md) | A service file carries an enabled switch | Accepted |
| [0009](docs/adr/0009-a-repository-turns-a-weforge-service-on-in-its-weforge-directory.md) | A repository turns a WeForge service on in its `.weforge` directory | Accepted |
| [0008](docs/adr/0008-a-change-s-slug-names-it-in-every-tool.md) | A change's slug names it in every tool | Accepted |
| [0007](docs/adr/0007-weforge-s-work-is-planned-in-its-issues.md) | WeForge's work is planned in its issues | Superseded |
| [0006](docs/adr/0006-ecosystem-decisions-are-public-in-weforge-commons.md) | Ecosystem decisions are public, in weforge-commons | Accepted |
| [0005](docs/adr/0005-a-change-is-designed-from-weforge-ecosystem.md) | A change is designed from weforge-ecosystem | Accepted |
| [0004](docs/adr/0004-a-sub-issue-is-worked-from-its-home.md) | A sub-issue is worked from its home | Superseded |
| [0003](docs/adr/0003-one-home-repository-per-change.md) | One home repository per change | Accepted |
| [0002](docs/adr/0002-a-service-follows-its-trunk-when-four-tests-hold.md) | A service follows its trunk when four tests hold | Accepted |
| [0001](docs/adr/0001-ecosystem-decisions-live-in-weforge-ecosystem.md) | Ecosystem decisions live in weforge-ecosystem | Superseded |

## License

This repository is licensed under the MIT License. See [LICENSE](LICENSE).
[ADR 0042](docs/adr/0042-weforge-commons-and-gazette-craft-take-the-mit-license-and-weforge-infra-takes-none-while-it-is-private.md)
records the decision and its reason.
