mod cipher;

fn main() {
    println!("AES-256 Encryption/Decryption Example");
    println!("Choose an option:");
    println!("1. AES-256 Encryption/Decryption");
    cipher::aes_cipher::aes_cipher();
}