// Klink with two cascaded 74HC595s. ZMK sends the high byte first.
use crate::{
    board,
    policy::{self, Wake},
};
use embassy_futures::select::{Either, Either4, select, select_array, select4};
use embassy_nrf::gpio::{Input, Level, Output};
use embassy_time::Timer;
use rmk::debounce::{DebounceState, DebouncerTrait, KeyState, default_debouncer::DefaultDebouncer};
use rmk::event::KeyboardEvent;
use rmk::macros::input_device;

const BITS: [u8; 12] = [0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 13];

#[input_device(publish = KeyboardEvent)]
pub struct Agar {
    rows: [Input<'static, embassy_nrf::mode::Async>; 4],
    data: Output<'static>,
    clock: Output<'static>,
    latch: Output<'static>,
    debounce: DefaultDebouncer<4, 12>,
    states: [[KeyState; 4]; 12],
    cursor: usize,
    busy: bool,
}

impl Agar {
    pub fn new(
        rows: [Input<'static, embassy_nrf::mode::Async>; 4],
        data: Output<'static>,
        clock: Output<'static>,
        latch: Output<'static>,
    ) -> Self {
        Self {
            rows,
            data,
            clock,
            latch,
            debounce: DefaultDebouncer::new(),
            states: [[KeyState::new(); 4]; 12],
            cursor: 0,
            busy: false,
        }
    }

    // Check the physical top-left switch before starting BLE, USB or storage.
    // Confirm that the row releases with all columns high to reject a stuck row.
    pub fn check_recovery(&mut self) {
        self.drive(0xffff);
        cortex_m::asm::delay(64_000);
        if self.rows[0].is_high() {
            self.drive(!(1 << BITS[0]));
            if self.rows[0].is_low() {
                cortex_m::asm::delay(3_200_000);
                if self.rows[0].is_low() {
                    self.drive(0xffff);
                    rmk::boot::jump_to_bootloader();
                }
            }
        }
        self.drive(0xffff);
    }

    fn drive(&mut self, mask: u16) {
        self.latch.set_low();
        for bit in (0..16).rev() {
            self.data.set_level(Level::from(mask & (1 << bit) != 0));
            self.clock.set_high();
            self.clock.set_low();
        }
        self.latch.set_high();
        cortex_m::asm::delay(320);
    }

    async fn wait_idle(&mut self) {
        self.drive(policy::ALL_COLUMNS);
        let mode = match select4(
            select_array(self.rows.each_mut().map(|pin| pin.wait_for_low())),
            board::OFF.wait(),
            board::POWER_CHANGE.wait(),
            Timer::after_secs(policy::IDLE_SECONDS),
        )
        .await
        {
            Either4::First(_) | Either4::Third(_) => return,
            Either4::Second(_) => Wake::F,
            Either4::Fourth(_) => Wake::Any,
        };
        if board::powered() {
            return;
        }
        board::BLANK.signal(true);
        // Keep listening while the last HID report drains. A new press cancels shutdown.
        let interrupted = select(
            select_array(self.rows.each_mut().map(|pin| pin.wait_for_low())),
            Timer::after_millis(150),
        )
        .await;
        if matches!(interrupted, Either::Second(_))
            && !board::powered()
            && self.rows.iter().all(|pin| pin.is_high())
        {
            self.system_off(mode);
        }
        board::BLANK.signal(false);
    }

    fn system_off(&mut self, mode: Wake) {
        use embassy_nrf::pac::{P0, gpio::vals::Sense};
        let (columns, rows) = policy::wake_mask(mode);
        self.drive(columns);
        cortex_m::interrupt::free(|_| {
            if board::powered() {
                return;
            }
            for (i, pin) in [30usize, 31, 29, 2].into_iter().enumerate() {
                let sense = if rows & (1 << i) != 0 {
                    Sense::Low
                } else {
                    Sense::Disabled
                };
                P0.pin_cnf(pin).modify(|w| w.set_sense(sense));
            }
            embassy_nrf::power::set_system_off();
            cortex_m::asm::dsb();
            loop {
                cortex_m::asm::wfe();
            }
        });
    }

    async fn read_keyboard_event(&mut self) -> KeyboardEvent {
        loop {
            while self.cursor < 48 {
                let col = self.cursor / 4;
                let row = self.cursor % 4;
                self.cursor += 1;
                if row == 0 {
                    self.drive(!(1 << BITS[col]));
                }
                let down = self.rows[row].is_low();
                let state = &mut self.states[col][row];
                self.busy |= down || state.pressed;
                if let DebounceState::Debounced = self
                    .debounce
                    .detect_change_with_debounce(row, col, down, state)
                {
                    state.toggle_pressed();
                    return KeyboardEvent::key(row as u8, col as u8, state.pressed);
                }
            }
            self.cursor = 0;
            if self.busy {
                self.drive(0xffff);
                Timer::after_micros(900).await;
            } else {
                self.wait_idle().await;
            }
            self.busy = false;
        }
    }
}
