use crate::{Color, Image};
use embassy_stm32::gpio::*;
use embassy_stm32::peripherals::*;
use embassy_time::{Ticker, Timer};

pub struct Matrix<'a> {
    sb: Output<'a>,
    lat: Output<'a>,
    rst: Output<'a>,
    sck: Output<'a>,
    sda: Output<'a>,
    rows: [Output<'a>; 8],
}

impl Matrix<'_> {
    /// Create a new matrix from the control registers and the individual
    /// unconfigured pins. SB and LAT will be set high by default, while
    /// other pins will be set low. After 100ms, RST will be set high, and
    /// the bank 0 will be initialized by calling `init_bank0()` on the
    /// newly constructed structure.
    /// The pins will be set to very high speed mode.
    #[allow(clippy::too_many_arguments)] // Necessary to avoid a clippy warning
    pub async fn new(
        pa2: PA2,
        pa3: PA3,
        pa4: PA4,
        pa5: PA5,
        pa6: PA6,
        pa7: PA7,
        pa15: PA15, // <Alternate<PushPull, 0>>,
        pb0: PB0,
        pb1: PB1,
        pb2: PB2,
        pc3: PC3,
        pc4: PC4,
        pc5: PC5,
    ) -> Self {
        // Configure the pins, with the correct speed and their initial state
        let mut matrix = Matrix {
            sb: Output::new(pc5, Level::High, Speed::VeryHigh),
            lat: Output::new(pc4, Level::High, Speed::VeryHigh),
            rst: Output::new(pc3, Level::Low, Speed::VeryHigh),
            sck: Output::new(pb1, Level::Low, Speed::VeryHigh),
            sda: Output::new(pa4, Level::Low, Speed::VeryHigh),
            rows: [
                Output::new(pb2, Level::Low, Speed::VeryHigh),
                Output::new(pa15, Level::Low, Speed::VeryHigh),
                Output::new(pa2, Level::Low, Speed::VeryHigh),
                Output::new(pa7, Level::Low, Speed::VeryHigh),
                Output::new(pa6, Level::Low, Speed::VeryHigh),
                Output::new(pa5, Level::Low, Speed::VeryHigh),
                Output::new(pb0, Level::Low, Speed::VeryHigh),
                Output::new(pa3, Level::Low, Speed::VeryHigh),
            ],
        };

        // wait 100 ms for proper reset
        Timer::after_millis(100).await;

        // set rst pin to high
        matrix.rst.set_high();

        // call init_blank0 to initialize the led matrix controller
        matrix.init_bank0();

        //activate bank 1
        matrix.sb.set_high();

        matrix
    }

    /// Make a brief high pulse of the SCK pin
    fn pulse_sck(&mut self) {
        // set sck to high
        self.sck.set_high();

        //  wait for 3 cycle (12.5 ns * 3) which is greater than the 25ns required
        for _i in 0..3 {
            cortex_m::asm::nop();
        }

        // reset the sck pin state
        self.sck.set_low();

        for _i in 0..3 {
            cortex_m::asm::nop();
        }
    }

    /// Make a brief low pulse of the LAT pin
    fn pulse_lat(&mut self) {
        //  wait for 3 cycle (12.5 ns * 3) which is greater than the 25ns required
        for _i in 0..3 {
            cortex_m::asm::nop();
        }

        // set lat to low
        self.lat.set_low();

        // wait one cycle (12.5 ns) which is greater than the 7ns required
        cortex_m::asm::nop();

        // reset to high lat
        self.lat.set_high();
    }

    /// Send a byte on SDA starting with the MSB and pulse SCK high after each bit
    fn send_byte(&mut self, pixel: u8) {
        for i in (0..=7).rev() {
            // loop from MSB bit 7 to LSB bit 0
            let bit = (pixel >> i) & 0x01;

            // set sda according to the value of each bit
            if bit == 1 {
                self.sda.set_high();
            } else {
                self.sda.set_low();
            }
            // pulse sck after each bit
            self.pulse_sck();
        }
    }

    /// Send a full row of bytes in BGR order and pulse LAT low. Gamma correction
    /// must be applied to every pixel before sending them. The previous row must
    /// be deactivated and the new one activated.
    pub fn send_row(&mut self, row: usize, pixels: &[Color]) {
        // send full row in BGR
        for pixel in pixels.iter().rev() {
            // apply gamma correction before sending
            let corrected_pix = pixel.gamma_correct();
            self.send_byte(corrected_pix.bleu);
            self.send_byte(corrected_pix.green);
            self.send_byte(corrected_pix.red);
        }
        // send pulse lat
        self.pulse_lat();

        // previous row are deactivated
        for i in 0..8 {
            if i == row - 1 {
                // only current row is activated
                self.rows[i].set_high();
            } else {
                self.rows[i].set_low();
            }
        }
    }

    /// Initialize bank0 by temporarily setting SB to low and sending 144 one bits,
    /// pulsing SCK high after each bit and pulsing LAT low at the end. SB is then
    /// restored to high.
    fn init_bank0(&mut self) {
        // activate bank0
        self.sb.set_low();
        for _led in 0..24 {
            for _bit in 0..6 {
                self.sda.set_high();
                self.pulse_sck();
            }
        }
        self.pulse_lat();
    }

    /// Display a full image, row by row, as fast as possible.
    pub async fn display_image(&mut self, image: &Image, ticks: &mut Ticker) {
        for i in 1..=8 {
            ticks.next().await;
            self.send_row(i, image.row(i));
        }
    }

    pub fn display_one_pixel(&mut self, row: usize, col: usize, color: Color) {
        let mut image = Image::default();
        image[(row, col)] = color;
        self.send_row(row, image.row(row));
    }
}
