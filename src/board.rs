use crate::policy::{self, FRAME_MS, Flashes, OFF_HOLD_MS, PROFILE_HOLD_MS};
use core::sync::atomic::{AtomicU16, Ordering};
use embassy_futures::select::{Either, Either5, select, select5};
use embassy_nrf::{gpio::Output, pac, saadc::Saadc};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Instant, Timer};
use rmk::channel::{BleProfileAction as Profile, request_profile};
use rmk::event::{
    ActionEvent, BatteryStatusEvent, ConnectionStatusChangeEvent, EventSubscriber,
    LedIndicatorEvent, StateEvent, SubscribableEvent, publish_event,
};
use rmk::state::{current_connection_status, set_preferred_connection};
use rmk::types::{
    action::Action,
    battery::{BatteryStatus, ChargeState},
    ble::BleState,
    connection::{ConnectionType, UsbState},
};

pub type BoardSignal<T> = Signal<CriticalSectionRawMutex, T>;
pub static OFF: BoardSignal<()> = Signal::new();
pub static POWER_CHANGE: BoardSignal<()> = Signal::new();
pub static BLANK: BoardSignal<bool> = Signal::new();
static MEASURE: BoardSignal<()> = Signal::new();
static DISPLAY: BoardSignal<Flashes> = Signal::new();
// Volatile counters for diagnostics. No timestamps or keystrokes are stored.
static BATTERY_REQUESTS: AtomicU16 = AtomicU16::new(0);
static PROFILE_REQUESTS: AtomicU16 = AtomicU16::new(0);
static MV: AtomicU16 = AtomicU16::new(0);

pub fn powered() -> bool {
    pac::POWER.usbregstatus().read().vbusdetect()
}

// Releasing the key commits a profile change. An interrupted hold never erases a bond.
#[embassy_executor::task]
pub async fn controls() {
    let mut events = ActionEvent::subscriber();
    let mut held = None;
    loop {
        let event = events.next_event().await;
        let key = event.keyboard_event;
        if key.pressed {
            held = match event.action {
                Action::User(id) => Some((id, key.source, Instant::now())),
                _ => None,
            };
            continue;
        }
        let Action::User(id) = event.action else {
            continue;
        };
        let Some((pressed, source, start)) = held else {
            continue;
        };
        if pressed != id || source != key.source {
            continue;
        }
        held = None;
        let ms = start.elapsed().as_millis();
        match id {
            0..=2 => {
                request_profile(Profile::Switch(id)).await;
                set_preferred_connection(ConnectionType::Ble);
                if ms >= PROFILE_HOLD_MS {
                    request_profile(Profile::ClearBond(Some(id))).await;
                }
            }
            3 | 4 => {
                request_profile(if id == 3 {
                    Profile::Next
                } else {
                    Profile::Previous
                })
                .await;
                set_preferred_connection(ConnectionType::Ble);
            }
            5 if ms >= PROFILE_HOLD_MS => request_profile(Profile::ClearBond(None)).await,
            6 => set_preferred_connection(ConnectionType::Usb),
            7 if ms >= 3000 => rmk::boot::jump_to_bootloader(),
            7 => cortex_m::peripheral::SCB::sys_reset(),
            8 if ms >= OFF_HOLD_MS && !powered() => OFF.signal(()),
            9 => MEASURE.signal(()),
            10 => {
                DISPLAY.signal(Flashes::profile(current_connection_status().selected));
                PROFILE_REQUESTS.fetch_add(1, Ordering::Relaxed);
            }
            _ => {}
        }
    }
}

#[embassy_executor::task]
pub async fn battery(mut adc: Saadc<'static, 1>) {
    let mut previous = None;
    let mut requested = false;
    loop {
        let mut sample = [0i16];
        adc.sample(&mut sample).await;
        let mv = policy::millivolts(sample[0]);
        MV.store(mv, Ordering::Relaxed);
        let status = match policy::percentage(mv) {
            None => BatteryStatus::Unavailable,
            Some(level) => BatteryStatus::Available {
                charge_state: if powered() {
                    ChargeState::Unknown
                } else {
                    ChargeState::Discharging
                },
                level: Some(level),
            },
        };
        if previous != Some(status) {
            publish_event(BatteryStatusEvent(status));
            previous = Some(status);
        }
        if requested {
            DISPLAY.signal(Flashes::battery(policy::percentage(mv)));
            BATTERY_REQUESTS.fetch_add(1, Ordering::Relaxed);
        }
        let periodic = Timer::after_secs(if powered() { 15 } else { 60 });
        requested = matches!(select(MEASURE.wait(), periodic).await, Either::First(()));
    }
}

// Read-only Vial custom GET 08 "AGAR". No raw key events or pairing data.
pub fn diagnostic(cmd: rmk::host::VialCustomCommand, req: &[u8], out: &mut [u8]) -> bool {
    if cmd != rmk::host::VialCustomCommand::Get || !req.starts_with(b"AGAR") {
        return false;
    }
    let s = current_connection_status();
    let p = s.selected_profile();
    let mv = MV.load(Ordering::Relaxed);
    out.fill(0);
    out[..4].copy_from_slice(b"AGAR");
    out[4..6].copy_from_slice(&mv.to_le_bytes());
    out[6] = policy::percentage(mv).unwrap_or(255);
    out[7] = powered() as u8;
    out[8] = s.selected + 1;
    out[9] = p.bonded as u8;
    out[10] = (p.state == BleState::Connected) as u8;
    out[11] = (s.preferred == ConnectionType::Ble) as u8;
    out[12..16].copy_from_slice(&(Instant::now().as_secs() as u32).to_le_bytes());
    let version = env!("CARGO_PKG_VERSION").as_bytes();
    const {
        assert!(env!("CARGO_PKG_VERSION").len() < 10);
    }
    out[16..16 + version.len()].copy_from_slice(version);
    out[26..28].copy_from_slice(&BATTERY_REQUESTS.load(Ordering::Relaxed).to_le_bytes());
    out[28..30].copy_from_slice(&PROFILE_REQUESTS.load(Ordering::Relaxed).to_le_bytes());
    true
}

#[embassy_executor::task]
pub async fn indicator(mut pins: [Output<'static>; 3]) {
    let mut connections = ConnectionStatusChangeEvent::subscriber();
    let mut battery = BatteryStatusEvent::subscriber();
    let mut leds = LedIndicatorEvent::subscriber();
    let mut previous = None;
    let mut start = Instant::now();
    let mut readout: Option<(Instant, Flashes)> = None;
    let mut blank = false;
    let mut usb = UsbState::Disabled;
    loop {
        let s = current_connection_status();
        if usb != s.usb {
            if s.usb == UsbState::Configured && usb != UsbState::Suspended {
                set_preferred_connection(ConnectionType::Usb);
            }
            usb = s.usb;
            POWER_CHANGE.signal(());
        }
        let profile = s.selected_profile();
        let connected = profile.state == BleState::Connected;
        let active = (s.selected, connected, profile.bonded, s.preferred);
        if previous != Some(active) {
            previous = Some(active);
            start = Instant::now();
        }
        // Use a separate timeline so status events never restart a readout.
        let now = Instant::now();
        let manual = readout.and_then(|(since, flashes)| {
            let frame = (now - since).as_millis() / FRAME_MS;
            flashes.frame(frame).map(|bits| (bits, since, frame))
        });
        if manual.is_none() {
            readout = None;
        }
        let (origin, step) = match manual {
            Some((_, since, frame)) => (since, frame),
            None => (start, (now - start).as_millis() / FRAME_MS),
        };
        let low = !powered()
            && matches!(
                BatteryStatusEvent::current().0,
                BatteryStatus::Available {
                    level: Some(0..=10),
                    ..
                }
            );
        let (bits, frames) = if blank {
            (0, 0)
        } else if let Some((bits, _, _)) = manual {
            (bits, 1)
        } else {
            policy::indicator(
                s.selected,
                connected,
                profile.bonded,
                step,
                low,
                LedIndicatorEvent::current().0.caps_lock(),
            )
        };
        for (i, pin) in pins.iter_mut().enumerate() {
            if bits & (1 << i) == 0 {
                pin.set_high()
            } else {
                pin.set_low()
            }
        }
        let timer = async {
            if frames == 0 {
                core::future::pending::<()>().await;
            }
            Timer::at(origin + Duration::from_millis((step + frames) * FRAME_MS)).await;
        };
        match select5(
            select(BLANK.wait(), DISPLAY.wait()),
            connections.next_event(),
            battery.changed(),
            leds.changed(),
            timer,
        )
        .await
        {
            Either5::First(Either::First(value)) => {
                blank = value;
                if value {
                    readout = None;
                }
            }
            Either5::First(Either::Second(flashes)) if !blank => {
                readout = Some((Instant::now(), flashes));
            }
            _ => {}
        }
    }
}
