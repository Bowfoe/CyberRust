use aes::Aes256;
use block_modes::block_padding::Pkcs7;
use block_modes::{BlockMode, Cbc};
use rand::Rng;

type Aes256Cbc = Cbc<Aes256, Pkcs7>;

pub fn aes_cipher() {
    // Generate a random key and IV for AES encryption.
    let  key = rand::thread_rng().r#gen::<[u8; 32]>();
    let iv = rand::thread_rng().r#gen::<[u8; 16]>();

    print!("Enter plaintext: ");
    let plaintext = b"Some string to encrypt";
    /*le aintext = String::new();
    //::stdin()
        .read_line(&mut plaintext)
        .expect("Failed to read input");*/

    // Encrypt the plaintext data.
    let cipher = Aes256Cbc::new_from_slices(&key, &iv).unwrap();
    let ciphertext = cipher.encrypt_vec(plaintext);   // Decrypt the ciphertext data.

    // Decrypt the ciphertext data.
    let cipher = Aes256Cbc::new_from_slices(&key, &iv).unwrap();
    let decrypted = cipher
        .decrypt_vec(&ciphertext)
        .expect("Failed to decrypt");

    println!("Original plaintext: {}", str::from_utf8(plaintext).expect("Plaintext is not valid UTF-8"));
    println!("Ciphertext: {:?}", ciphertext);
    println!("Decrypted plaintext: {}",
        String::from_utf8(decrypted).expect("Decrypted text is not valid UTF-8")
    );
}
