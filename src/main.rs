use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_hal::prelude::*;

fn main() -> anyhow::Result<()> {
    let peripherals = Peripherals::take().unwrap();
    let sda = peripherals.pins.gpio21;
    let scl = peripherals.pins.gpio22;
    let config = I2cConfig::new().baudrate(100.kHz().into());
    let mut i2c = I2cDriver::new(peripherals.i2c0, sda, scl, &config)?;
    const I2C_ADDRESS: u8 = 0x53;
    const REG_DATAX0: u8 = 0x32;
    let command_a: [u8; 2] = [0x2C, 0x0B];
    let command_b: [u8; 2] = [0x31, 0x09];
    let command_c: [u8; 2] = [0x2D, 0x08];
    match i2c.write(I2C_ADDRESS, &command_a, esp_idf_hal::delay::BLOCK) {
        Ok(_) => println!("コマンドの書き込みに成功しました。"),
        Err(e) => println!("書き込みエラー: {:?}", e),
    }
    match i2c.write(I2C_ADDRESS, &command_b, esp_idf_hal::delay::BLOCK) {
        Ok(_) => println!("コマンドの書き込みに成功しました。"),
        Err(e) => println!("書き込みエラー: {:?}", e),
    }
    match i2c.write(I2C_ADDRESS, &command_c, esp_idf_hal::delay::BLOCK) {
        Ok(_) => println!("コマンドの書き込みに成功しました。"),
        Err(e) => println!("書き込みエラー: {:?}", e),
    }
    FreeRtos::delay_ms(100);
    let mut read_buffer: [u8; 6] = [0; 6];
    loop {
        match i2c.write_read(
            I2C_ADDRESS,
            &[REG_DATAX0],
            &mut read_buffer,
            esp_idf_hal::delay::BLOCK,
        ) {
            Ok(_) => {
                println!("データの読み込みに成功しました。");
                let x = i16::from_le_bytes([read_buffer[0], read_buffer[1]]);
                let y = i16::from_le_bytes([read_buffer[2], read_buffer[3]]);
                let z = i16::from_le_bytes([read_buffer[4], read_buffer[5]]);
                let acceleration_calculated: [f32; 3] = calc_acceleration(x, y, z);
                println!(
                    "X: {}, Y: {}, Z: {}",
                    acceleration_calculated[0],
                    acceleration_calculated[1],
                    acceleration_calculated[2]
                );
            }
            Err(e) => println!("読み込みエラー: {:?}", e),
        }
        FreeRtos::delay_ms(1000);
    }
}

fn calc_acceleration(x: i16, y: i16, z: i16) -> [f32; 3] {
    let mut out_x = 0.0;
    let mut out_y = 0.0;
    let mut out_z = 0.0;

    if (x as i32 >= 32768) {
        out_x = ((x as i32 - 65536) as f32) * 0.004;
    } else {
        out_x = (x as f32) * 0.004;
    };
    if (y as i32 >= 32768) {
        out_y = ((y as i32 - 65536) as f32) * 0.004;
    } else {
        out_y = (y as f32) * 0.004;
    };
    if (z as i32 >= 32768) {
        out_z = ((z as i32 - 65536) as f32) * 0.004;
    } else {
        out_z = (z as f32) * 0.004;
    };
    let response: [f32; 3] = [out_x, out_y, out_z];
    return response;
}

/*
 * 参考文献
 * https://s-design-tokyo.com/use_adxl345_i2c/


*/
