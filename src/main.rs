#![no_std]
#![no_main]

mod board;
mod keymap;
mod matrix;
mod policy;
mod vial;

use defmt::{info, unwrap};
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_nrf::gpio::{Input, Output};
use embassy_nrf::interrupt::{self, InterruptExt};
use embassy_nrf::mode::Async;
use embassy_nrf::peripherals::{RNG, SAADC, USBD};
use embassy_nrf::saadc::{self, AnyInput, Input as _, Saadc};
use embassy_nrf::usb::Driver;
use embassy_nrf::usb::vbus_detect::HardwareVbusDetect;
use embassy_nrf::{Peri, bind_interrupts, pac, rng, usb};
use nrf_mpsl::Flash;
use nrf_sdc::mpsl::MultiprotocolServiceLayer;
use nrf_sdc::{self as sdc, mpsl};
use panic_probe as _;
use rmk::ble::{BleTransport, SDC_PACKET_SIZE, SDC_RX_BUFFERS, SDC_TX_BUFFERS};
use rmk::config::{
    BehaviorConfig, BleBatteryConfig, DeviceConfig, PositionalConfig, RmkConfig, StorageConfig,
    VialConfig,
};
use rmk::host::HostService;
use rmk::keyboard::Keyboard;
use rmk::usb::UsbTransport;
use rmk::watchdog::Nrf52Watchdog;
use rmk::{KeymapData, initialize_keymap_and_storage, run_all};
use static_cell::StaticCell;
use vial::{VIAL_KEYBOARD_DEF, VIAL_KEYBOARD_ID};

bind_interrupts!(struct Irqs {
    GPIOTE => embassy_nrf::gpio::InterruptHandler<embassy_nrf::peripherals::P0_02>,
        embassy_nrf::gpio::InterruptHandler<embassy_nrf::peripherals::P0_29>,
        embassy_nrf::gpio::InterruptHandler<embassy_nrf::peripherals::P0_30>,
        embassy_nrf::gpio::InterruptHandler<embassy_nrf::peripherals::P0_31>;
    USBD => usb::InterruptHandler<USBD>;
    SAADC => saadc::InterruptHandler;
    RNG => rng::InterruptHandler<RNG>;
    EGU0_SWI0 => nrf_sdc::mpsl::LowPrioInterruptHandler;
    CLOCK_POWER => nrf_sdc::mpsl::ClockInterruptHandler, usb::vbus_detect::InterruptHandler;
    RADIO => nrf_sdc::mpsl::HighPrioInterruptHandler;
    TIMER0 => nrf_sdc::mpsl::HighPrioInterruptHandler;
    RTC0 => nrf_sdc::mpsl::HighPrioInterruptHandler;
});

#[embassy_executor::task]
async fn mpsl_task(mpsl: &'static MultiprotocolServiceLayer<'static>) -> ! {
    mpsl.run().await
}

const UNLOCK_KEYS: &[(u8, u8)] = &[(0, 0), (0, 11)];

fn build_sdc<'d, const N: usize>(
    p: nrf_sdc::Peripherals<'d>,
    rng: &'d mut rng::Rng<Async>,
    mpsl: &'d MultiprotocolServiceLayer,
    mem: &'d mut sdc::Mem<N>,
) -> Result<nrf_sdc::SoftdeviceController<'d>, nrf_sdc::Error> {
    sdc::Builder::new()?
        .support_adv()
        .support_peripheral()
        .support_dle_peripheral()
        .support_phy_update_peripheral()
        .support_le_2m_phy()
        .peripheral_count(rmk::ble::NUM_HOST_LINKS as u8)?
        .buffer_cfg(
            SDC_PACKET_SIZE as u16,
            SDC_PACKET_SIZE as u16,
            SDC_TX_BUFFERS,
            SDC_RX_BUFFERS,
        )?
        .build(p, rng, mpsl, mem)
}

/// Initializes the SAADC peripheral in single-ended mode on the given pin.
fn init_adc(adc_pin: AnyInput, adc: Peri<'static, SAADC>) -> Saadc<'static, 1> {
    // Then we initialize the ADC. We are only using one channel in this example.
    let mut config = saadc::Config::default();
    config.oversample = saadc::Oversample::Over8x;
    let mut channel_cfg = saadc::ChannelConfig::single_ended(adc_pin.degrade_saadc());
    channel_cfg.time = saadc::Time::_40US;
    interrupt::SAADC.set_priority(interrupt::Priority::P3);

    saadc::Saadc::new(adc, Irqs, config, [channel_cfg])
}

fn ble_addr() -> [u8; 6] {
    let ficr = pac::FICR;
    let high = u64::from(ficr.deviceid(1).read());
    let addr = high << 32 | u64::from(ficr.deviceid(0).read());
    let addr = addr | 0x0000_c000_0000_0000;
    unwrap!(addr.to_le_bytes()[..6].try_into())
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    info!("Hello RMK BLE!");
    // Initialize the peripherals and nrf-sdc controller
    let p = embassy_nrf::init(Default::default());
    // Initialize IO Pins
    use embassy_nrf::gpio::{Level, OutputDrive, Pull};
    spawner.spawn(board::controls().unwrap());
    spawner.spawn(
        board::indicator([
            Output::new(p.P1_11, Level::High, OutputDrive::Standard),
            Output::new(p.P1_10, Level::High, OutputDrive::Standard),
            Output::new(p.P0_03, Level::High, OutputDrive::Standard),
        ])
        .unwrap(),
    );
    let mut matrix = matrix::Agar::new(
        [
            Input::new_async(p.P0_30, Irqs, Pull::Up),
            Input::new_async(p.P0_31, Irqs, Pull::Up),
            Input::new_async(p.P0_29, Irqs, Pull::Up),
            Input::new_async(p.P0_02, Irqs, Pull::Up),
        ],
        Output::new(p.P0_28, Level::High, OutputDrive::Standard),
        Output::new(p.P1_13, Level::Low, OutputDrive::Standard),
        Output::new(p.P1_00, Level::High, OutputDrive::Standard),
    );

    matrix.check_recovery();

    let mpsl_p =
        mpsl::Peripherals::new(p.RTC0, p.TIMER0, p.TEMP, p.PPI_CH19, p.PPI_CH30, p.PPI_CH31);
    let lfclk_cfg = mpsl::raw::mpsl_clock_lfclk_cfg_t {
        source: mpsl::raw::MPSL_CLOCK_LF_SRC_RC as u8,
        rc_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_CTIV as u8,
        rc_temp_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_TEMP_CTIV as u8,

        accuracy_ppm: 500,
        skip_wait_lfclk_started: mpsl::raw::MPSL_DEFAULT_SKIP_WAIT_LFCLK_STARTED != 0,
    };
    static MPSL: StaticCell<MultiprotocolServiceLayer> = StaticCell::new();
    static SESSION_MEM: StaticCell<mpsl::SessionMem<1>> = StaticCell::new();
    let mpsl = MPSL.init(unwrap!(mpsl::MultiprotocolServiceLayer::with_timeslots(
        mpsl_p,
        Irqs,
        lfclk_cfg,
        SESSION_MEM.init(mpsl::SessionMem::new())
    )));
    spawner.spawn(mpsl_task(&*mpsl).unwrap());
    let sdc_p = sdc::Peripherals::new(
        p.PPI_CH17, p.PPI_CH18, p.PPI_CH20, p.PPI_CH21, p.PPI_CH22, p.PPI_CH23, p.PPI_CH24,
        p.PPI_CH25, p.PPI_CH26, p.PPI_CH27, p.PPI_CH28, p.PPI_CH29,
    );
    let mut rng = rng::Rng::new(p.RNG, Irqs);
    let mut sdc_mem = sdc::Mem::<
        {
            rmk::ble::calculate_sdc_memory_size(
                0,
                rmk::ble::NUM_HOST_LINKS,
                SDC_PACKET_SIZE,
                SDC_TX_BUFFERS,
                SDC_RX_BUFFERS,
            )
        },
    >::new();
    let sdc = unwrap!(build_sdc(sdc_p, &mut rng, mpsl, &mut sdc_mem));

    // Initialize usb driver
    let driver = Driver::new(p.USBD, Irqs, HardwareVbusDetect::new(Irqs));

    // Initialize flash
    let flash = Flash::take(mpsl, p.NVMC);

    // Initialize the ADC.
    // We are only using one channel for detecting battery level
    let adc_pin = p.P0_05.degrade_saadc();
    let saadc = init_adc(adc_pin, p.SAADC);
    // Wait for ADC calibration.
    saadc.calibrate().await;

    // Keyboard config
    let keyboard_device_config = DeviceConfig {
        vid: 0x9d5b,
        pid: 0x2660,
        bcd_version: 0x0040,
        manufacturer: "KBDFans",
        product_name: "Agar Micro RMK",
        ..DeviceConfig::default()
    };
    let vial_config = VialConfig::new(VIAL_KEYBOARD_ID, VIAL_KEYBOARD_DEF, UNLOCK_KEYS);
    let ble_battery_config = BleBatteryConfig::default();
    let storage_config = StorageConfig {
        start_addr: 0xE4000,
        num_sectors: 6,
        ..Default::default()
    };
    let rmk_config = RmkConfig {
        device_config: keyboard_device_config,
        vial_config,
        ble_battery_config,
        storage_config,
    };

    // Initialze keyboard stuffs
    // Initialize the storage and keymap
    let mut keymap_data = KeymapData::new(keymap::get_default_keymap());
    let key_config = PositionalConfig::default();
    let mut behavior_config = BehaviorConfig::default();
    use rmk::types::morse::{MorseMode, MorseProfile};
    behavior_config.morse.default_profile = MorseProfile::new(
        Some(false),
        Some(MorseMode::HoldOnOtherPress),
        Some(260),
        Some(260),
    )
    .with_quick_tap_timeout_ms(Some(240));
    behavior_config
        .morse
        .profiles
        .push(
            MorseProfile::new(Some(false), Some(MorseMode::Normal), Some(200), Some(200))
                .with_quick_tap_timeout_ms(Some(180)),
        )
        .unwrap();
    // Match the Agar mod-morph. Only right Shift survives the Grave chord.
    use rmk::types::{
        fork::{Fork, StateBits},
        keyboard_macros::MacroOp,
        modifier::ModifierCombination as M,
    };
    use rmk::{k, special};
    behavior_config
        .fork
        .forks
        .push(Fork::new(
            special!(GraveEscape),
            k!(Escape),
            k!(Grave),
            StateBits {
                modifiers: M::LSHIFT | M::RSHIFT | M::LGUI | M::RGUI,
                ..Default::default()
            },
            StateBits::default(),
            M::RSHIFT,
            false,
        ))
        .unwrap();
    // A Vial import encodes LT without an RMK profile index. Reattach
    // the tap-preferred profile even after remapping LT(1, Space).
    behavior_config
        .fork
        .forks
        .push(Fork::new(
            rmk::lt!(1, Space),
            rmk::ltp!(1, Space, 0),
            rmk::ltp!(1, Space, 0),
            StateBits::default(),
            StateBits::default(),
            M::default(),
            false,
        ))
        .unwrap();
    // The last Vial combo and macro slots are editable like any other slot.
    static MACROS: [&[MacroOp]; 32] = {
        let mut table: [&[MacroOp]; 32] = [&[]; 32];
        table[31] = keymap::VERSION_TEXT;
        table
    };
    behavior_config.keyboard_macros = &MACROS;
    behavior_config.combo.timeout = embassy_time::Duration::from_millis(20);
    behavior_config.combo.combos[7] = Some(rmk::keyboard::combo::Combo::new(
        rmk::types::combo::Combo::new([k!(Q), k!(Backspace)], rmk::macros!(31), Some(0)),
    ));
    let (keymap, mut storage) = initialize_keymap_and_storage(
        &mut keymap_data,
        flash,
        &storage_config,
        &mut behavior_config,
        &key_config,
    )
    .await;

    // Initialize the matrix and keyboard
    let mut keyboard = Keyboard::new(&keymap).with_external_user_keys();
    let host_service =
        HostService::new(&keymap, &rmk_config).with_custom_handler(board::diagnostic);

    spawner.spawn(board::battery(saadc).unwrap());

    let mut usb_transport = UsbTransport::new(driver, rmk_config.device_config.clone())
        .with_host_service(&host_service);
    let mut ble_transport =
        BleTransport::new(sdc, ble_addr(), rmk_config).with_host_service(&host_service);

    let mut watchdog_runner = Nrf52Watchdog::default_runner(p.WDT);

    run_all!(
        matrix,
        storage,
        usb_transport,
        ble_transport,
        keyboard,
        watchdog_runner
    )
    .await;
}
