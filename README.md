# peripheral-kempston-sinclair-zx-spectrum-mouse

The Kempston mouse interface for the ZX Spectrum, as a Rust crate you can use
on its own.

| Crate | Registry |
|---|---|
| [`emu198x-peripheral-kempston-sinclair-zx-spectrum-mouse`](https://github.com/emu198x/peripheral-kempston-sinclair-zx-spectrum-mouse/tree/main/crates/emu198x-peripheral-kempston-sinclair-zx-spectrum-mouse) | [crates.io](https://crates.io/crates/emu198x-peripheral-kempston-sinclair-zx-spectrum-mouse) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The Spectrum machines that accept one use it.

## What it models

Kempston Micro Electronics' mouse interface counts the mouse's quadrature
pulses into two free-running 8-bit counters. It exposes them, with the buttons,
on three partially decoded ports. The crate models:

- **Buttons:** read at `$FADF`, active low. Bit 0 is right, bit 1 is left and
  bit 2 is middle, for interfaces wired for three buttons.
- **X counter:** read at `$FBDF`. It rises as the mouse moves right.
- **Y counter:** read at `$FFDF`. It rises as the mouse moves up.
- **Wrapping:** the counters are 8 bits wide and wrap. Software reads a
  counter twice and takes the difference.
- **Attachment:** an unattached interface claims no port, so a read falls
  through to the machine's floating bus.

It implements the `Peripheral` trait from
[`emu198x-bus-sinclair-zx-spectrum`](https://crates.io/crates/emu198x-bus-sinclair-zx-spectrum).
A machine that owns one calls its hooks from its own bus handler. The crate
depends on no machine.

It models a single interface. The source does not distinguish hardware
revisions, and I have not checked whether any behaves differently.

## Using it

```rust
use emu198x_bus_sinclair_zx_spectrum::Peripheral;
use emu198x_peripheral_kempston_sinclair_zx_spectrum_mouse::{
    KempstonMouse, MouseButton,
};

let mut mouse = KempstonMouse {
    attached: true,
    ..KempstonMouse::new()
};
mouse.move_by(3, -2);
mouse.set_button(MouseButton::Left, true);
assert_eq!(mouse.read(0xFBDF), 3);
assert_eq!(mouse.read(0xFADF), 0b1111_1101);
```

The [API documentation](https://docs.rs/emu198x-peripheral-kempston-sinclair-zx-spectrum-mouse)
is on docs.rs.

## How it is checked

The tests are unit tests in
[`src/lib.rs`](https://github.com/emu198x/peripheral-kempston-sinclair-zx-spectrum-mouse/blob/main/crates/emu198x-peripheral-kempston-sinclair-zx-spectrum-mouse/src/lib.rs).
The port decoding is the ZX Spectrum Next's, from *ZX Spectrum Next Programming
Notes* (Theodore (Alex) Evans, 2019).

| Area | Checked against |
|---|---|
| Port decoding | The ZX Spectrum Next's port table, for all 65,536 ports (see Uncertainties) |
| Counter wrapping and Y direction | The crate's own behaviour; no outside source named |
| Buttons | The crate's own behaviour; no outside source named |

No test here compares the crate with a real Kempston mouse interface.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Akempston-sinclair-zx-spectrum-mouse),
where this crate's issues carry the
`chip:kempston-sinclair-zx-spectrum-mouse` label. This list was last checked
against it on 10 December 2026.

No accuracy bugs are open against this crate.

## Uncertainties

These are places where I don't know that the crate is right.

- **Port decoding.** I have no document or measurement for the original
  interface. The crate ignores A12 to A15 and decodes every other address line,
  as the ZX Spectrum Next does. A real interface may answer more ports than that.

## Not modelled

Nothing is recorded as deliberately left out.

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use this crate on its own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the Spectrum model and interface make, include
the program or port reads involved, and say what real hardware does and how
you know: a manual page, a recording, or a test from a suite.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

The crate is versioned on its own and bumps only when it changes; see the
[changelog](https://github.com/emu198x/peripheral-kempston-sinclair-zx-spectrum-mouse/blob/main/crates/emu198x-peripheral-kempston-sinclair-zx-spectrum-mouse/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crate and publishes it.

Licensed under MIT or Apache-2.0, whichever you prefer. The repository's
`docs/provenance.md` says how we checked the code.
