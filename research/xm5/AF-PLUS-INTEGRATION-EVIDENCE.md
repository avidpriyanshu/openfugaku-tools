# X-M5 1.30 AF+ Integration-Point Evidence

Status: **static service facts located; AF+ hook not yet identified**

This record is intentionally conservative. It documents what the repository currently proves and what it does not prove. It is not a patch target and it does not authorize physical-camera access or any firmware write.

## Verified repository evidence

- Firmware identity is `xm5-130`, body `xm5`, version `1.30`.
- The generated X-M5 1.30 progress record reports the static-analysis milestone **“Service-mode entry, debug gate and FF80 memory access located”** as passed. This is repository evidence that the analysis artifacts exist; it is not yet an operator-verified physical session.
- The public service page documents the safe exit rule: remove the battery to leave service mode; do not switch the camera off in service mode.
- The public generated catalog does not expose a complete, verified X-M5 button sequence in a `service-workflow.generated.json` file. The exact human entry procedure therefore still requires confirmation from the underlying analysis artifact or a maintainer.
- The cataloged flash reader uses the `xp5-cmd-callback` transport and names the `flash_read` reader plus its request and dispatch ranges.
- The cataloged settings record identifies stock configuration source, configuration and saved-copy regions, and several derived/profile fields. This is evidence for configuration storage layout, not evidence of AF+ semantics.
- The cataloged memory reservations identify `main_heap`, `font_library` and `language_fonts`. They do not identify an AF+ runtime allocation or AF state object.
- The X-M5 catalog currently has no `service-workflow.generated.json`. Therefore the public catalog does not provide a verified physical service-mode workflow for this body.
- The X-M5 1.30 XP5 boot manifest places the AE/contrast-AF statistics banks at `0xff800000` and `0xff8075a0`, each `0x75a0` bytes, and explicitly states that the statistics model writes frames there so contrast AF can see the scene. This is the strongest current X-M5-specific AF data seam, but it is not yet the controller/state-transition hook needed for AF+.
- A real X-M5 1.30 emulator boot was run from the verified public update with Unicorn: it reached a strict run with no frontier or unmodeled accesses. A second run accepted timed `S1` hold/release actions without an execution failure. These runs validate the stock emulator path, not AF+ firmware behavior.
- The emulator-facing AF+ target and integration tests are now merged separately; they intentionally do not claim this statistics-bank seam is an AF+ patch point.

## What this does not prove

- A flash reader is not a safe AF patch point.
- A settings layout is not proof that new AF+ fields can be added safely.
- UI names are not proof of the internal autofocus state machine.
- Another body's AF offsets are not valid X-M5 offsets.
- Emulator boot, focus and lens tests do not prove physical X-M5 deployment.

## Blocker

Ticket #7 cannot identify a safe X-M5 AF integration point from current catalog evidence alone. The next evidence required is one of:

1. A newly derived X-M5 1.30 firmware fact that ties a focus-setting or focus-state transition to an observable call/data boundary.
2. A verified, read-only X-M5 FF80 session that permits inspection of the relevant runtime state after the service/debug workflow is established.
3. Maintainer-provided X-M5 1.30 evidence that is independently reproducible in the emulator or catalog generator.

Until one of those exists, the AF+ controller remains an emulator behavior contract only. No firmware target is recorded here.

## Latest emulator instrumentation

A stock X-M5 1.30 run was instrumented without loading a mod or writing any camera state:

```text
engine: unicorn
execution_policy: exact
run: 10 guest seconds
watch_writes: 0xff800000:0x75a0, 0xff8075a0:0x75a0
result: guest-time-limit
frontier: []
unmodeled: []
```

The run executed the real firmware path cleanly, but emitted no writes to either AE/contrast-AF statistics bank and did not expose a focus-state transition. The final processor state remained in the stock wait loop (`core 0 pc 0x994c0`; cores 1-3 pc `0x15ec5fc`). This is useful negative evidence: the current boot/input scenario does not reach the AF statistics producer or AF controller, so it cannot identify the AF+ hook.

The next emulator-only step is to establish a reproducible path into the shooting/focus loop, or derive the relevant firmware call/data boundary from the X-M5 corpus before adding any AF+ hook claim.

## Candidate input stimulus check

The X-M5 control catalog maps the shutter half-press to debug key `S1` and full press to `S1` followed by `S2`. A timed emulator run exercised both sequences:

```text
S1 hold at 2000 ms
S2 hold at 3000 ms
S2 release at 5000 ms
S1 release at 6000 ms
S1 hold/release at 7000/9000 ms
```

The run completed cleanly, but the firmware stayed in the same wait-loop PCs and did not enter the cataloged scanner callbacks (`0x1517940`, `0x1516a48`, `0x1516c3c`) when those PCs were watched. Therefore `S1`/`S2` is a valid delivered input candidate but not yet a proven stimulus for the shooting/focus path in this emulator configuration. The required event remains unidentified.

The immediate prerequisite gap is now explicit in the catalog: `catalog/firmware/xm5/1.30/firmware.json` declares only `start.kind = "loader"` and has no generated observation or REC-readiness facts. The host therefore has no X-M5-specific application-ready boundary to wait for or verify before dispatching focus input. The next engineering step is to derive and record that application/event-consumer boundary from the X-M5 1.30 corpus, rather than adding another guessed input sequence.

A corpus-source check found no checked-in X-M5 function-index/store artifact beyond the generated catalog records. The downloaded public `.DAT` is also not a standalone decompression input: `fujimod-decompress` rejects it at page-size validation (`0x36333733`, expected `0x4000`). Therefore no application-ready address is being guessed from the raw update; the missing corpus/export or a maintainer-supplied X-M5 fact is now the explicit dependency for this milestone.

A focused post-change handoff run was bounded at 100,000,000 instructions with the two local startup-context commits present (`ffb4ad221`, `e774ed751`). It completed with `instruction-limit` rather than host timeout:

```text
execution_mode: strict
frontier: []
instructions_by_core: [64324013, 10170429, 9772457, 14607567, 1125534]
guest_seconds: 0.066553881
wall_seconds: 2.789260459
devices: 40
first_frame: null
shooting_screen: null
interactive_window_count: 0
```

This is useful negative evidence: the added NAND hand-off context and upper DDR PHY ranges expand clean execution and allow activity on core 4, but they do not yet demonstrate a loader-to-application transition or REC readiness. The commits remain local and unpushed; no additional model component is justified by this run alone.

A static handoff inventory now gives bounded candidates without claiming a transition:

```text
loader section:       0x00081000 .. 0x0009f2c0
initial loader PC:    0x000991ec
loader x21 context:   0x0001e9f0
camera-app section:   0x011c1000 .. 0x02dc7e20
recording-app section:0x02d9b000 .. 0x043ad000
ui-overlays section:  0x060bb000 .. 0x06fc0c00
REC mode word:        0x02a467e0 = 3 (restart fact)
```

A 100-million-instruction trace with PC watches on the loader entry and the three section bases produced no watched application-entry hit, while remaining strict and frontier-free. These are static targets for the next trace, not a proven handoff: the missing fact is the loader exit branch or context consumer that transfers control into `camera-app`.

A bounded read-only dump of the loaded X-M5 1.30 loader section (`0x81000..0x9ffff`) and a 64 KiB dump at the cataloged camera-app base were disassembled with the repository session tooling plus Capstone. The cache helper ending at `0x9ca2c` is confirmed as the cache-maintenance routine: it reads `CLIDR_EL1`/`CCSIDR_EL1`, selects cache levels, issues `DC CISW`/`DC CSW`, performs `DSB SY`, and returns at `0x9ca2c`. Its internal early-exit gate is `0x9c994: cbz w3, 0x9ca2c`; that is before the return, not the caller's post-return gate. The linear bytes after the return (`0x9ca30`) begin a separate MIDR/MPIDR helper and cannot be treated as caller code.

The same bounded dumps contain no direct AArch64 `BL` target to `0x9c984`/`0x9ca2c` in the loader or camera-app slices, and a 100,000-instruction run with PC watches on `0x9c984` and `0x9ca2c` recorded no entry. A separate cataloged restart symbol, `data_cache_clean` at `0x15dbaac`, is now resolved from a read-only dump. Its direct call is `0x15dbacc: bl 0x15db9d0`; the callee returns at `0x15dbaac`'s caller continuation `0x15dbad0`, whose first instructions are only the stack epilogue (`ldp x29, x30` / `ret`). The callee itself calls `0x9ca30`, which is the separate MIDR/MPIDR helper—not `0x9c984`—and then uses `blr x20` only when its status result is zero. Thus this symbol gives a verified direct call/return chain but no post-cache readiness branch. The caller above `data_cache_clean` is now identified in the loaded application dump: `0x15dbcdc: bl 0x15dbaac`, inside a helper beginning at `0x15dbcc4`. Its gate is explicit: `orr x0, x0, x1; cbnz x0, 0x15dbcec`. Only when both incoming arguments are zero does it call `data_cache_clean`; otherwise it calls `0x9c888` and `0x15dbc40`, then returns. After `data_cache_clean` returns, control goes through `0x15dbce0`'s epilogue and returns—still no readiness branch.

The indirect cache path is also structurally narrowed. `0x9c8a0` is the common range/cache-operation dispatcher. For operation values `1` or `2`, it branches to `0x9c91c`; `0x9c91c` tests `x3` and calls `0x9c984` only when `x3 == 0`, otherwise it performs the line-based `DC CIVAC`/`DC CVAC` loop. A 16 MiB read-only dump of the camera-app image (`0x11c1000..0x21c1000`) was scanned with Capstone for direct `BL` targets to `0x9c878`, `0x9c880`, `0x9c888`, `0x9c8a0`, `0x9c91c`, `0x9c984`, and `0x9ca30`; no such direct call appeared. The dispatcher therefore remains reachable only through an unresolved indirect/function-pointer path in the available image, and the operation/arguments cannot be attributed to an application caller yet. The same caller scan was extended to a 16 MiB recording-app dump (`0x2d9b000..0x3d9b000`). It contains no direct `BL` to `0x9c8a0`/`0x9c984`/`0x9c91c` and no `BLR` instruction in the scanned slice. The earlier caller-scan conclusion therefore needs correction: the first Capstone sweep used linear disassembly without `skipdata`, so it could stop at embedded data and under-report indirect branches. Re-running aligned disassembly with `skipdata` finds many legitimate `BR`/`BLR` sites in the camera-app, recording-app, and ui-overlay sections. It still finds no direct `BL` target to `0x9c8a0`, `0x9c91c`, or `0x9c984`, but the earlier claim that the application slices contained no indirect branches is withdrawn. The corrected `BLR` scan now has concrete indirect-call examples, but none resolves to the cache dispatcher statically. In camera-app code, for example, `0x11cf20c` calls `blr x0` after loading a callback from `[x22,#0x3c90]`; `0x11cfd7c` calls `blr x21` after loading `[x23,x19,lsl #3]`; and the `0x11de7f8..0x11dea98` cluster repeatedly loads callback slots such as `[x22,#0xba8]`/`[x25,#0xbb8]` before `blr x1`/`blr x2`. These are genuine function-table/callback paths, but their table contents are not embedded as direct `0x9c8a0` pointers in the dump. A strict 1-billion-instruction runtime watch was added for representative callback sites `0x11cf20c`, `0x11cfd7c`, `0x11de7f8`, `0x11dea98` and for `0x9c8a0`/`0x9c984`. The run remained frontier-free but did not hit any watched callback or dispatcher PC, and produced no application/REC observable or resolved callback target. Slot writes were not promoted to absolute watches because the relevant bases (`x22`, `x23`, `x25`, etc.) are runtime object pointers rather than fixed physical addresses; watching an invented absolute address would not establish provenance. Critical correction: the recent runtime status proves that application code is reachable. In the strict 200-million-instruction run, cores reported `LR=0x15dbeac` while executing the loader cache helper at `0x9ca0c`/`0x9c9e8`, and the same run's later status showed `PC=0x15ec5fc`; both addresses lie inside the cataloged camera-app section `0x11c1000..0x2d9b000`. The earlier interpretation of `0x15ec5fc` as merely an idle/worker location was wrong. This is handoff evidence at the execution-range level, although it does not yet prove application-ready UI/REC state or an AF transition. The callback watch still recorded no representative `BLR` site, so the next gate is application execution context/callback initialization, not loader reachability.

The candidate state word at `0x2a467e0` is now instrumented at runtime. A strict 200-million-instruction run recorded repeated reads on core 0 from `0x2a467e0`, with callers including `0x11f37ac → 0x142d8dc → 0x142d968`, `0x16094e8 → 0x160a77c`, and `0x143d580 → 0x142b204 → 0x142d8dc`; no write watch fired for `0x2a467e0..0x2a467ff`. This proves the word is actively consumed by camera-app code under the current boot context, but the watch does not expose its value and the cataloged `=3` remains a static candidate, not a verified REC state. Static correlation of the runtime reader is now concrete. `0x1437fb4` loads the candidate word at `0x2a467e0` and branches on its values (`5`, `6`, `7`, `8`, `0xe`, then masks bit 1 and compares the resulting state with `4`). A separate event path at `0x142d938` calls `0x143d570`, reloads the same `0x2a467e0`, and explicitly gates `0x142d8bc` on `w1 == 3` (`0x142d954: cmp w1,#3; 0x142d958: b.eq 0x142d964`). The gated routine emits event/request code `0xAFD` through `0x11f5bd8`, using the object at `0x2251b88`; it does not itself prove that the word is REC mode. The producer/source is identified statically. Function `0x13fe3e4` computes the same state address (`0x2a467e0`) and writes `w19` at `0x13fe428`; immediately before that it saves the prior state to `0x2a467e4`. Known callers are `0x1409230`, `0x1409324`, and `0x14176a4`; the initialization caller at `0x14176a4` passes `w0 = 0`, while the two event/control callers pass their incoming state value. Runtime watch coverage of `0x2a467e0..0x2a467ff` saw reads but no writes in the bounded 200M run, so the producer is not yet observed on the active path.

`0xAFD` is not a unique handler ID: the image contains many producers that call the generic request/event routine `0x11f5bd8` with `w0 = 0xAFD`, including `0x13d73cc`, `0x13d7468`, `0x142b210`, `0x142b59c`, and `0x142d8e8`. The state-gated `0x142d8bc` path is therefore one concrete `AFD` producer, not proof that `AFD` is a REC event. The missing transition is now observed and its condition is resolved. A strict 1-billion-instruction run with a widened watch captured the full state pipeline:

- startup clears `0x2a467e0..0x2a467ff` via `0x15dc938`, then `0x141722c` initializes current state (`+0x0`) to `1`;
- `0x1413fa8` stores an incoming event/state selector at `+0x14` (`0x2a467f4`), and its branch at `0x1414030..0x1414040` writes pending state `3` to `+0x0c` (`0x2a467ec`) when the selector is `1` and the pending slot is zero;
- runtime evidence captured exactly that write: `0x1414040`, value `3`, LR `0x1414410`;
- `0x14091d8` copies pending `+0x0c` into `+0x10` (`0x2a467f0`);
- `0x140b2c8` shifts the state history and writes `+0x0c` into current `0x2a467e0`; runtime captured `0x140b2f4`, value `3`, LR `0x1417f74`.

The transition is therefore a state-machine promotion: selector `1` → pending `3` → current `3`, executed from the `0x1417f68 → 0x14143f8` control path. This is stronger readiness evidence, but it is still not labeled REC: the upstream source of selector `1` and the consumer of current state `3` remain to be tied to a real input event. Upstream and consumer tracing now separates the selector from the state value. The runtime promotion to pending `3` occurs inside `0x14143f8`: its `0x141440c` call always invokes `0x1413f9c` with selector `1` (`mov w0,#1`), while its incoming `w0` is retained separately as `w19`. The active caller is `0x1417f68`, reached after `0x1417f64` forwards the `w1` argument of the enclosing function `0x1417eec`; that enclosing function is called from `0x16094e4`. Thus selector `1` is an internal transition request emitted by the `0x1417eec` control path, not yet a direct physical S1/S2 value.

Current state `3` has multiple concrete consumers. The transition routine itself checks `0x2a467e0 == 3` at `0x1417f84` and branches to `0x1417ff8`, where it calls `0x1422a30`, `0x14224dc`, `0x141a138`, and `0x1437c6c`. Other application consumers include `0x140f840`, `0x13eac44`, `0x1432248`, `0x1436374`, `0x1437ae4`, `0x1437c18`, `0x1438124`, `0x14182fc`, and `0x142d954`; several gate event dispatch, object setup, or mode-dependent operations on state `3`. This establishes state-3 fan-out into camera application behavior, but the evidence does not yet identify it as REC or connect `0x16094e4` to S1/S2. The upstream chain into the selector request is now resolved to an initialization/control routine, not a shutter input. `0x160a778` calls `0x16094b4`; `0x16094b4` sets `0x2b1a898 = 1`, loads a mode/config value from `0x0ef074`, and calls `0x1417eec` at `0x16094e4`. The enclosing `0x1417eec` receives that loaded value as `w1`, forwards it at `0x1417f64`, and then `0x1417f68 → 0x14143f8` emits internal selector `1`. Static scanning found no other direct caller of `0x16094b4` or `0x1417eec`.

The S1/S2 correlation run used both timed `S1/S2` actions and state/write watches. It reproduced the same boot-time transition at guest times `0.054–0.068 s`, including `0x1414040` pending `3` and `0x140b2f4` current `3`; no additional state-3 transition attributable to the scheduled S1/S2 actions was observed before the bounded guest-time run ended. Therefore the known `1 → 3` promotion is currently a boot/control initialization transition, not evidence of S1/S2. The input-scanner path is now grounded in the X-M5 1.30 control table. S1 is scanner `row-8`, event `7`, physical key `14`, source callback `0x1518964`; S2 is scanner `row-9`, event `8`, physical key `15`, source callback `0x1516274`. Both use `kind_5`, binary bounds `0..1`, and are distinct from the boot/control state-machine path. The catalog still marks both targets unclaimed.

A bounded interactive run with timed S1/S2 actions watched `0x1518964`, `0x1516274`, `0x1417eec`, and `0x14143f8`. It reached the known boot transition but produced no runtime entry at either S1/S2 scanner callback and no additional state transition after the scheduled actions. This is a useful negative boundary: the current emulator boot does not yet reach the scanner callbacks, so no causal S1/S2 → state/AF claim is justified. Runtime evidence corrects the prior boundary claim. The previous watch targeted `0x1519160`, but the active X-M5 initialization entry is `0x15189cc`, called directly from `0x16093dc` inside `0x16093c0`. A strict 1-billion-instruction run reached this chain at guest time `0.025641 s` and recorded `0x15189e8` writing the scanner callback/context pointer `0x1445fd4` to `0x227b460`, followed by scanner table setup through `0x15187e4`, `0x151797c`, `0x151638c`, and `0x1516398`. The runtime writes include scanner entries `0x6`, `0xb`, `0x18`, `0xaf`, and `0x17` into the table at `0x227b4c0..0x227b4e4`, with the table count advancing to `5`, then the setup code clears those entries.

Therefore scanner initialization and callback registration are not absent: the active initialization path is `0x16093c0 → 0x15197d0 → 0x15189cc → 0x15187e4`, and it does execute. The unresolved boundary is later: the run still produced no S1/S2 callback entries at `0x1518964` or `0x1516274`, and no observed dispatch into the registered callback after initialization. The earlier claim that the scanner subsystem was never registered/enabled is withdrawn and replaced with this runtime-proven initialization path. Post-init dispatch is now runtime-visible. The dispatcher gate at `0x1517ab0` repeatedly reads the registered callback pointer `0x227b460` and scanner lock/state `0x227b704`; runtime read watches hit `0x1517ab4`, `0x1517adc`, and `0x1517b10` at `0.025884–0.025917 s`, with callers through `0x1517bec → 0x1517d34 → 0x1519108 → 0x16093e0`. This proves the dispatcher is being entered and testing its callback/lock gate after initialization. The registered pointer is non-null (`0x1445fd4`).

The runtime row/event values seen during setup are `0x6`, `0xb`, `0x18`, `0xaf`, and `0x17`, each paired with value `1`; they are inserted at `0x227b4c0..0x227b4e4`, counted through `0x227b6c8`, then cleared by `0x1517d34`. S1 event `7` and S2 event `8` do not appear in this active setup batch. Later dispatcher reads continue at guest times `0.051327`, `0.084280`, `0.128563`, and `0.135723 s`, but no runtime entry reaches the S1/S2 source callbacks `0x1518964`/`0x1516274` and no callback-target execution is observed. The queue producer is now localized. `0x1516370` appends `(event,value)` pairs to queue storage `0x227b4c0` with count at `0x227b6c8`; `0x1517c70` drains that queue by calling `0x1517b30(event,value)` and clearing each slot. The event wrapper then forwards through `0x1517ab0`. Static callers of `0x1516370` pass table-derived row IDs or fixed non-shutter events; no active call site in the examined path writes literal event `7` or `8`. The runtime queue watch confirms only setup events `0x6`, `0xb`, `0x18`, `0xaf`, and `0x17` were inserted, then drained/cleared.

The debug-key contract exposes an important duplicate-row correction. X-M5 1.30 has multiple S1/S2-labelled rows: row-8/9 and row-61/62 are `kind_5` unclaimed duplicates, while the shutter control is actually claimed to **row-18/event-7** and **row-19/event-8**. Those rows have physical keys `25`/`26`, `kind_4`, source `0`/`1`, and targets `control/shutter_button`. Therefore `0x1518964`/`0x1516274` are not the authoritative shutter delivery callbacks; they belong to unclaimed duplicate scanner rows. The real debug-key bridge should resolve `S1`/`S2` through the claimed row-18/19 shutter binding.

Tracing `session.set_position` through `emulator-controls::panel::prepare` reveals the remaining bridge gap. A shutter position is only driven when its selected keys resolve to an electrical `WireKind` term; the compiler then builds masks and scanner acknowledgements from `source.scanner_record`. For momentary controls, it explicitly rejects a position when the key has no electrical source or no checked scanner acknowledgment. The authoritative row-18/19 records in `control-ids.generated.json` are claimed to `shutter_button`, but both have `electrical: null`; they provide row/event metadata (`physical_key 25/26`, event `7/8`, `kind_4`, source `0/1`) without a realizable electrical term.

A cross-model scan found no verified X-M5 electrical mapping to reuse. Existing Fujifilm models consistently represent claimed S1/S2 as GPIO terms with `expected_level: false`, but the scanner sources and bounds are model-specific: common mappings use source `2/3`, physical keys `7/8`, and combined ranges such as `1..32/34`; X-M5’s authoritative rows are physical keys `25/26`, source `0/1`, and `kind_4`. No X-M5 body catalog entry defines a `controls-gpio-*` or shutter GPIO connection, and no existing model shares this X-M5 row/source tuple.

`0x9efb0` is now resolved statically as the source-peripheral reader. It validates source IDs `0..14`, computes `0xff906010 + (source << 2)`, performs a 32-bit MMIO read, masks the result with `0x0fff`, and stores the 16-bit value at the caller’s buffer:

```text
source 0  -> 0xff906010 -> 0x227b440 -> physical key 25
source 1  -> 0xff906014 -> 0x227b442 -> physical key 26
source 5  -> 0xff906024
source 6  -> 0xff906028
source 8  -> 0xff906030
source 9  -> 0xff906034
```

The row-18/19 records’ bounds are also visible in the loaded table: source 0 accepts `1..1`, and source 1 accepts `1..2`. Runtime initialization read source 0 as `0x0a99` and source 1 as `0x0fff`, so neither satisfied its row’s bounds. This identifies the exact X-M5 input register block and source bounds without guessing a GPIO model. Polarity is still not established: the firmware masks 12-bit values and applies range tests, but the current evidence does not prove whether an asserted shutter level should be represented by `0`, `1`, or another register value.

The value-generation path is not a GPIO pad path in the current XP5 model. The firmware source reader directly samples the ADC-like block at `0xff906000 + 0x10 + source*4`; the repository exposes generic XP5 GPIO input controls, but no X-M5 wiring connects S1/S2 to this source block. The post-action trace confirms polling continues while values do not transition and the queue remains at fallback event `0x22`.

The minimal evidence-backed logical stimulus is therefore precise but not yet physically realizable through the current adapter: make the masked register value at `0xff906010` equal exactly `1` for S1, and make `0xff906014` equal `1` or `2` for S2. Those values are the loaded row-18/19 acceptance bounds; they are not a guessed polarity. A valid implementation must produce those values through the X-M5 peripheral/input model and then observe row-18/19 acceptance and queue events `7/8`. I am not injecting register values, adding a generic GPIO route, or changing queue behavior. The remaining artifact is the X-M5 ADC/input value-generation model that can produce the two bounded values under a supported stimulus.

```text
0x9ccb4 .. 0x9ccc4  compare / conditional branch back to 0x9ccb4
0x9ccc8 .. 0x9cccc  second conditional branch back to 0x9cca8
0x9ccd8             branch back to 0x9cc70
```

No trace entry reached `0x11c1000`, `0x2d9b000`, or `0x60bb000`. The immediate static target is therefore the loader wait-loop’s condition and the state/register it polls, not another application-base watch. No new hardware range is justified until that exit condition is identified.

The wait-loop decode corrected the earlier interpretation. `0x9ccb4..0x9ccc4` is an AArch64 cache-maintenance loop, not an application-ready register poll:

```text
0x9cc58  mrs x0, clidr_el1
0x9cc84  msr csselr_el1, x10
0x9cc8c  mrs x1, ccsidr_el1
0x9ccbc  dc isw, x11
0x9ccc4  b.ge 0x9ccb4
```

It iterates cache levels from `CLIDR_EL1`/`CCSIDR_EL1` and issues `DC ISW`; it contains no MMIO load or application-state read. A longer 1-billion-instruction run remained strict/frontier-free but still ended with no application/REC state; representative status PCs included idle/worker locations `0x15ec5fc`, `0x6b40718`, and `0x867f4`, with all cores eventually waiting. The next static target is the caller that invokes this cache routine and the subsequent loader gate, not the cache loop itself.

## X-M5 row-18/19 input peripheral investigation

A bounded read-only comparison of the existing X-M5 1.30 application dump, catalog table, MMIO metadata, and saved runtime report produced partial but concrete evidence. The firmware scanner table is at `0x1e25040`, stride `0x30`; rows 18 and 19 contain the following decoded fields:

```text
row 18: physical_key=25, kind=4, source=0, lower=1, upper=1
row 19: physical_key=26, kind=4, source=1, lower=1, upper=2
```

These values match `control-ids.generated.json` and confirm the row identities, but they do not identify an electrical peripheral, GPIO bank, bit, polarity, or debounce source. The application-side generic scanner reader `0x14bcbe4` accepts scanner indexes only through `0x0e` and calls loader helper `0x9efb0`; that helper reads `0xff906010 + index*4` and returns the low 12 bits. It therefore cannot be the reader for row 18/19, and no X-M5-specific application-side mapping from their `kind=4, source=0/1` fields to that MMIO block was found.

The saved `xm5-input` runtime report records one access to a device identified as `gpio-ports` at base `0xff907000` in the M4 domain, plus accesses to `keyed-io-group-control` at `0xff904000`. It records no row-18/19 PC, register offset, bit value, polarity, or source-to-row conversion, and the saved board state does not expose a row-specific GPIO route. This is not sufficient to assign a GPIO/WireKind mapping. No mapping was invented, no queue event was injected, and no model or firmware was changed.

The exact missing artifact is one of: (a) the X-M5 M4/peripheral corpus or route table that maps source `0/1` to an absolute register and bit/polarity, or (b) a synchronized stock trace containing the `0xff907000`/related peripheral access PC, register offset/value, row conversion, and resulting event `7/8` queue write. The existing firmware image and traces establish the row metadata but not the electrical bridge.

## Bounded row-18/19 MMIO trace attempt

One stock X-M5 1.30 trace was run with the existing model and timed S1/S2 actions, watching reads at `0xff907000:0x1000` and `0xff904000:0x1000`, plus writes at queue storage `0x227b4c0:0x20`. No queue data was injected and no model, firmware, hardware, or SD state was changed.

The attempt did not reach the required observation boundary. Trace recording hit the 25-second host limit after only `0.01` guest seconds, before the scheduled S1/S2 actions at 2–9 seconds. The run ended with `frontier=[]` and `unmodeled=[]`; per-core instructions were `[9995999, 3723263, 3733461, 3755050, 0]`. The report showed 216 accesses to `keyed-io-group-control` at `0xff904000`, but no `gpio-ports` access at `0xff907000`, no row-conversion PC/value, and no queue write that could be attributed to event `7` or `8`. The capped instruction trace contains only `{core, pc, size}` entries and no MMIO/watch payload.

This is a bounded negative result, not evidence that the peripheral is absent: the trace overhead stopped execution before the input actions. The row-18/19 electrical bridge remains unresolved. A useful next artifact must be a lower-overhead synchronized trace or an X-M5 M4/peripheral route-table export that records the `0xff907000` access offset/value, source-to-row conversion, and event `7/8` queue write.

## Safety boundary

Do not attempt an undocumented service-mode button sequence. Do not use the camera OFF switch in service mode. Do not execute RAM code, write internal flash or deploy an AF+ payload based on this record.
