mod funai_des;

use clap::Parser;
use std::fs::{File, OpenOptions};
use std::io::{Write, Read};

use funai_des::{funai_des_decrypt, funai_des_encrypt};

#[derive(Parser, Debug)]
struct Args {
    /// dec (decrypt), enc (encrypt)
    action: String,
    key: String,
    input_file: String,
    output_file: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if args.action == "dec" {
        println!("Action: Decrypt");
    } else if args.action == "enc" {
        println!("Action: Encrypt");
    } else {
        println!("Invalid action! Please use dec (decrypt) or enc (encrypt)!");
        return Ok(())
    }

    let key = hex::decode(args.key)?;
    println!("Key: {:02x?}", key);

    let in_file = args.input_file;
    println!("Input file: {}", in_file);

    let out_file = args.output_file;
    println!("Output file: {}", out_file);

    let mut file = File::open(in_file)?;
    let mut data = Vec::new();
    file.read_to_end(&mut data)?;

    let key_array: [u8; 4] = key.as_slice().try_into()?;
    let key_u32 = u32::from_le_bytes(key_array);

    let out_data = if args.action == "dec" {
        funai_des_decrypt(&data, key_u32)
    } else if args.action == "enc" {
        funai_des_encrypt(&data, key_u32)
    } else {
        panic!("Invalid action");
    };

    let mut out_file = OpenOptions::new().write(true).create(true).open(out_file)?;      
    out_file.write_all(&out_data)?;

    println!("- Saved {}rypted file!", args.action);

    Ok(())
}