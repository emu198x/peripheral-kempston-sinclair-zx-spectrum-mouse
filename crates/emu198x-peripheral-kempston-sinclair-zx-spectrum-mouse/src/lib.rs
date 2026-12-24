//! The Kempston mouse interface.
//!
//! The interface counts the mouse's quadrature pulses into two free-running
//! 8-bit counters and exposes them, with the buttons, on three partially
//! decoded ports. Software reads a counter twice and takes the difference, so
//! the counters simply wrap.
//!
//! | Port | Reads |
//! |---|---|
//! | `$FADF` | buttons, active low: bit 0 right, bit 1 left, bit 2 middle |
//! | `$FBDF` | X counter, rising to the right |
//! | `$FFDF` | Y counter, rising as the mouse moves *up* |
//!
//! Address lines A12 to A15 are ignored and the rest are decoded, as on the ZX
//! Spectrum Next. We have no document for the original interface's decoding.
//! None of these ports is a Kempston joystick's `$1F`.

use emu198x_bus_sinclair_zx_spectrum::Peripheral;

/// A Kempston mouse button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    /// The right button, bit 0.
    Right,
    /// The left button, bit 1.
    Left,
    /// The middle button, bit 2, on interfaces wired for three.
    Middle,
}

impl MouseButton {
    /// The button's bit on the buttons port.
    #[must_use]
    pub const fn mask(self) -> u8 {
        match self {
            Self::Right => 0b001,
            Self::Left => 0b010,
            Self::Middle => 0b100,
        }
    }

    /// Resolves a host button name: `left`, `right` or `middle`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "middle" => Some(Self::Middle),
            _ => None,
        }
    }
}

/// The interface's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct KempstonMouse {
    /// Whether the interface is plugged in. An absent interface claims no
    /// ports, so they read the floating bus.
    pub attached: bool,
    /// The horizontal counter.
    pub x: u8,
    /// The vertical counter.
    pub y: u8,
    /// Pressed buttons, as [`MouseButton::mask`] bits. They are active high
    /// here; the port inverts them.
    pub buttons: u8,
}

/// Which of the three registers a port selects.
enum Register {
    Buttons,
    X,
    Y,
}

impl KempstonMouse {
    /// An unplugged interface.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            attached: false,
            x: 0,
            y: 0,
            buttons: 0,
        }
    }

    /// Moves the mouse by a host delta: `dx` to the right and `dy` *down*, as
    /// hosts report it. The Y counter rises as the mouse moves up, so `dy` is
    /// subtracted. The counters are 8 bits wide and wrap.
    pub fn move_by(&mut self, dx: i32, dy: i32) {
        self.x = self.x.wrapping_add(dx as u8);
        self.y = self.y.wrapping_sub(dy as u8);
    }

    /// Presses or releases a button.
    pub fn set_button(&mut self, button: MouseButton, pressed: bool) {
        if pressed {
            self.buttons |= button.mask();
        } else {
            self.buttons &= !button.mask();
        }
    }

    /// The mouse register that an I/O read of `port` selects, if any.
    ///
    /// This is the ZX Spectrum Next's decoding, from the port table in "ZX Spectrum
    /// Next Programming Notes" (Theodore (Alex) Evans, 9 October 2019). We have no
    /// document for the original Kempston interface's own decoding, which may differ.
    fn register(port: u16) -> Option<Register> {
        // The Next ignores A12-A15 and decodes every other address line.
        match port & 0x0FFF {
            0x0ADF => Some(Register::Buttons),
            0x0BDF => Some(Register::X),
            0x0FDF => Some(Register::Y),
            _ => None,
        }
    }
}

impl Peripheral for KempstonMouse {
    fn claims_port(&self, port: u16) -> bool {
        self.attached && Self::register(port).is_some()
    }

    fn read(&mut self, port: u16) -> u8 {
        match Self::register(port) {
            Some(Register::Buttons) => !self.buttons,
            Some(Register::X) => self.x,
            Some(Register::Y) => self.y,
            None => 0xFF,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attached() -> KempstonMouse {
        KempstonMouse {
            attached: true,
            ..KempstonMouse::new()
        }
    }

    #[test]
    fn an_unplugged_interface_claims_nothing() {
        let m = KempstonMouse::new();
        for port in [0xFADF, 0xFBDF, 0xFFDF] {
            assert!(!m.claims_port(port));
        }
    }

    #[test]
    fn the_canonical_ports_decode_to_their_registers() {
        let mut m = attached();
        m.x = 0x12;
        m.y = 0x34;
        m.set_button(MouseButton::Left, true);
        assert_eq!(m.read(0xFADF), 0b1111_1101);
        assert_eq!(m.read(0xFBDF), 0x12);
        assert_eq!(m.read(0xFFDF), 0x34);
    }

    #[test]
    fn only_a12_to_a15_are_ignored() {
        let m = attached();
        for port in 0..=u16::MAX {
            let canonical = matches!(port | 0xF000, 0xFADF | 0xFBDF | 0xFFDF);
            assert_eq!(m.claims_port(port), canonical, "{port:04X}");
        }
    }

    #[test]
    fn an_unknown_port_reads_high() {
        let mut m = attached();
        assert_eq!(m.read(0xFAFF), 0xFF);
    }

    #[test]
    fn motion_wraps_and_y_rises_upwards() {
        let mut m = attached();
        m.move_by(3, -2);
        assert_eq!((m.x, m.y), (3, 2));
        m.move_by(-5, 4);
        assert_eq!((m.x, m.y), (254, 254));
    }

    #[test]
    fn buttons_press_and_release() {
        let mut m = attached();
        m.set_button(MouseButton::Right, true);
        m.set_button(MouseButton::Middle, true);
        assert_eq!(m.read(0xFADF), 0b1111_1010);
        m.set_button(MouseButton::Right, false);
        assert_eq!(m.read(0xFADF), 0b1111_1011);
        assert_eq!(MouseButton::from_name("middle"), Some(MouseButton::Middle));
        assert_eq!(MouseButton::from_name("fire"), None);
    }

    #[test]
    fn every_documented_button_name_resolves() {
        for (name, button) in [
            ("left", MouseButton::Left),
            ("right", MouseButton::Right),
            ("middle", MouseButton::Middle),
        ] {
            assert_eq!(MouseButton::from_name(name), Some(button), "{name}");
        }
    }
}
