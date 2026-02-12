use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};

fn main() {
    let password = b"password123";
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(password, &salt)
        .expect("Failed to hash password")
        .to_string();

    println!("Argon2 hash for 'password123':");
    println!("{}", password_hash);
}
