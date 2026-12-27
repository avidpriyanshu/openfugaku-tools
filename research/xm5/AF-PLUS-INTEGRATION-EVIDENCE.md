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
- Searches of the X-M5 catalog for focus-related terms find controls, bulk and UI naming evidence, but no AF+ controller, subject-selection hook, or X-M5-specific focus state transition suitable for a patch target.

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

## Safety boundary

Do not attempt an undocumented service-mode button sequence. Do not use the camera OFF switch in service mode. Do not execute RAM code, write internal flash or deploy an AF+ payload based on this record.
