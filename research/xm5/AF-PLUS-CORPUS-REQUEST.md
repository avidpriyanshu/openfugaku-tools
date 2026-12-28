# X-M5 1.30 Corpus / Readiness Fact Request

Purpose: unblock emulator-only tracing of the real X-M5 1.30 application and AF event-consumer path. This request does not authorize a firmware patch, SD-card build, RAM execution, or physical-camera action.

## Required artifact

Provide one of the following, with provenance:

1. The X-M5 1.30 function-index/store export that maps the verified firmware image to function boundaries and call/data references; or
2. A maintainer-generated readiness fact committed in the catalog using the existing `rec-readiness.generated.json` shape, plus the source analysis used to derive it.

The artifact must identify the exact firmware image by:

- firmware ID: `xm5-130`
- version: `1.30`
- update SHA-256: `0ee53160737b770ca9927b11885140228df1142d2694ba2e8e32b127f205c03c`
- CPU/ISA and load address mapping
- corpus/index generation command or commit

## Minimum readiness fact

Identify the application-ready boundary, not just the loader entry:

- application entry or handoff PC
- a stable UI mode word: address, width, and REC value
- a stable system mode word: address, width, and REC value
- pending-input word or readiness mask, if present
- menu-active word, if present
- identity bytes/range proving the addresses belong to X-M5 1.30
- the transition or call path that changes the mode from boot/loader to shooting/REC

Each address needs its address space, firmware-relative evidence, and the instruction/function that reads or writes it.

## AF event-consumer evidence

Once the application boundary is identified, provide the smallest reproducible chain for one half-press:

```text
input scanner row / debug event
  -> event dispatch function
  -> shooting-mode consumer
  -> focus or AF state read/write
```

For every link, provide:

- function address and size
- caller/callee relationship or data reference
- relevant constant, field offset, or state address
- whether the evidence is static, emulator-observed, or both
- an emulator stimulus and expected observable state change

The existing candidate scanner references `0x1517940`, `0x1516a48`, and `0x1516c3c` must be confirmed or rejected from the X-M5 1.30 corpus rather than assumed to be the consumer path.

## Acceptance test after receipt

The emulator must run stock X-M5 1.30 with:

1. no frontier or unmodeled accesses;
2. the readiness words reaching their documented REC values;
3. a delivered half-press reaching the documented event consumer;
4. an observable focus/AF state transition or a documented refusal reason; and
5. no mod, firmware write, SD-card deployment, or physical-camera action.

Until these facts are supplied and independently reproduced, AF+ remains an emulator behavior contract and no firmware hook or patch target is recorded.

## X-M5 scanner electrical-bridge request

This is the current blocking request. Supply either a corpus artifact or a stock-emulator trace; do not satisfy it with a copied mapping from another body and do not write queue storage directly.

### Required identity

The evidence must be for the exact `xm5-130` image, version `1.30`, SHA-256 `0ee53160737b770ca9927b11885140228df1142d2694ba2e8e32b127f205c03c`, with the CPU/load-address mapping stated.

### Required scanner facts

Resolve the claimed shutter rows:

- S1: row-18, event `7`, physical key `25`, `kind_4`, source `0`
- S2: row-19, event `8`, physical key `26`, `kind_4`, source `1`

For each row, provide:

- the input peripheral/register block and absolute address;
- the register/bit or mask that represents asserted and released levels;
- polarity (`expected_level`) and debounce/settling behavior;
- source bounds (`lower`/`upper`) and how they map to physical keys `25/26`;
- the firmware function that samples or converts the source into scanner rows;
- the function/data path that calls the queue producer `0x1516370`;
- static reference plus emulator-observed read/write evidence, including PC and guest time.

### Runtime trace request

Run unmodified stock X-M5 1.30 with a supported input stimulus that exercises the real peripheral path. Capture, in one synchronized trace:

```text
peripheral/register read or input-level change
  -> scanner sample/row conversion
  -> queue append at 0x1516370
  -> write of event 7 or 8 to 0x227b4c0...
  -> drain at 0x1517c70 / dispatch at 0x1517b30
  -> S1/S2 consumer
```

The trace must show the actual event/value pair, callback/consumer PC, row state before and after, and enough context to distinguish setup events `0x6, 0xb, 0x18, 0xaf, 0x17` from shutter events `7/8`. If the stock image never reads a candidate peripheral or never produces `7/8`, provide the negative trace and the corpus/static evidence that identifies the missing hardware model instead.

### Acceptance rule

Do not add a `WireKind`, polarity, bounds, or GPIO connection until the X-M5-specific evidence supplies all required fields or explicitly proves the input is not electrically modeled. A successful result is either a reproducible row-18/19 path to events `7/8`, or a documented stock-firmware refusal/missing-peripheral boundary. Hardware, SD-card, firmware-flash, RAM-code, and direct queue injection remain out of scope.
