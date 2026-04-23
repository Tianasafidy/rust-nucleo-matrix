#![no_std]
#![no_main]

use defmt::info;
use defmt_rtt as _; // global logger
use embassy_executor::Spawner;
use embassy_stm32 as _; // Just to link it in the executable (it provides the vector table)
use embassy_stm32::Config;
use embassy_stm32::bind_interrupts;
use embassy_stm32::gpio::*;
use embassy_stm32::peripherals::*;
use embassy_stm32::rcc::*;
use embassy_stm32::usart;
use embassy_stm32::usart::Uart;
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Ticker, Timer};
use futures::future::FutureExt;
use heapless::box_pool;
use heapless::pool::boxed::{Box as PoolBox, BoxBlock};
use panic_probe as _; // panic handler
use tp_led_matrix::{Color, Image, Matrix}; // for now_or_never

box_pool!(POOL: Image);
static NEXT_IMAGE: Signal<ThreadModeRawMutex, PoolBox<POOL>> = Signal::new();

#[embassy_executor::main]
async fn main(spanwer: Spawner) {
    // Setup the clocks at 80MHz using HSI (by default since HSE/MSI
    // are not configured): HSI(16MHz)×10/2=80MHz. The flash wait
    // states will be configured accordingly.
    let mut config = Config::default();
    config.rcc.hsi = true;
    config.rcc.pll = Some(Pll {
        source: PllSource::HSI,
        prediv: PllPreDiv::DIV1,
        mul: PllMul::MUL10,
        divp: None,
        divq: None,
        divr: Some(PllRDiv::DIV2), // 16 * 10 / 2 = 80MHz
    });

    config.rcc.sys = Sysclk::PLL1_R;
    let p = embassy_stm32::init(config);

    // create a led matrix
    let matrix = Matrix::new(
        p.PA2, p.PA3, p.PA4, p.PA5, p.PA6, p.PA7, p.PA15, p.PB0, p.PB1, p.PB2, p.PC3, p.PC4, p.PC5,
    )
    .await;

    info!("Starting blinker task");
    // start the blinker task
    spanwer.spawn(blinker(p.PB14)).unwrap();

    // Code to put in the main function:
    // Statically reserve space for three `Image` objects, and let them
    // be managed by the pool `POOL`.
    unsafe {
        static mut MEMORY: [BoxBlock<Image>; 3] = [const { BoxBlock::new() }; 3];
        // By defaut, mutable reference static data is forbidden. We want
        // to allow it.
        #[allow(static_mut_refs)]
        for block in &mut MEMORY {
            POOL.manage(block);
        }
    }

    info!("Starting Led Matrix");
    spanwer.spawn(display_image(matrix)).unwrap();

    info!("Starting serial receiver");
    spanwer
        .spawn(serial_receiver(
            p.USART1, p.PB7, p.PB6, p.DMA1_CH5, p.DMA1_CH4,
        ))
        .unwrap();

    if let Ok(initial) = POOL.alloc(Image::gradient(Color::RED)) {
        NEXT_IMAGE.signal(initial);
    }
}

#[embassy_executor::task]
async fn blinker(green_led: PB14) {
    let mut led = Output::new(green_led, Level::Low, Speed::Medium);
    loop {
        for _ in 0..3 {
            led.set_high();
            Timer::after_millis(50).await;
            led.set_low();
            Timer::after_millis(50).await;
        }
        Timer::after_millis(800).await;
    }
}

#[embassy_executor::task]
async fn display_image(mut matrix: Matrix<'static>) {
    let mut tick = Ticker::every(Duration::from_hz(640)); // 8 lines × 80 Hz

    //wait for the first image provided by either main() or the UART task.
    let mut image = NEXT_IMAGE.wait().await;

    loop {
        matrix.display_image(&image, &mut tick).await;

        // nn‑blocking check for a fresher image
        if let Some(new_image) = NEXT_IMAGE.wait().now_or_never() {
            image = new_image; // drop 
        }
    }
}

#[embassy_executor::task]
async fn serial_receiver(
    uart: USART1,
    rx_pin: PB7,
    tx_pin: PB6,
    dma_rx: DMA1_CH5,
    dma_tx: DMA1_CH4,
) {
    let mut uart_config = usart::Config::default();
    uart_config.baudrate = 38400;

    bind_interrupts!(struct Irqs {
        USART1 => usart::InterruptHandler<USART1>;
    });

    let mut uart_rx = Uart::new(uart, rx_pin, tx_pin, Irqs, dma_tx, dma_rx, uart_config).unwrap();

    let mut byte = [0u8; 1];

    loop {
        uart_rx.read(&mut byte).await.unwrap();
        if byte[0] != 0xFF {
            continue;
        }

        let mut img_box = POOL
            .alloc(Image::default())
            .expect("Image pool exhausted, should never happen with triple buffering");
        let buf = img_box.as_mut();

        let mut n: usize = 0;
        while n < buf.len() {
            uart_rx.read(&mut buf[n..]).await.unwrap();

            // if another 0xFF shows up in‑frame, realign
            if let Some(k) = (0..buf.len()).rev().find(|&i| buf[i] == 0xFF) {
                buf.rotate_right(k);
                n = k;
            } else {
                break;
            }
        }

        NEXT_IMAGE.signal(img_box);
    }
}
