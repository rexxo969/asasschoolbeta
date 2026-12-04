// PIN guru dibaca dari variabel PIN_GURU saat build. Yang masuk ke APK hanya
// hasil hash Argon2 + salt, bukan PIN aslinya.
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("cargo:rerun-if-env-changed=PIN_GURU");
    let pin = std::env::var("PIN_GURU").unwrap_or_default();
    let pin = pin.trim();
    let isi = if pin.is_empty() {
        println!("cargo:warning=PIN_GURU belum diatur: Mode Guru dinonaktifkan");
        "None".to_string()
    } else {
        assert!(
            (6..=8).contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit()),
            "PIN_GURU harus 6 sampai 8 angka"
        );
        let waktu = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let salt = (waktu ^ u128::from(std::process::id()) << 64).to_le_bytes();
        let mut hash = [0u8; 32];
        argon2::Argon2::default()
            .hash_password_into(pin.as_bytes(), &salt, &mut hash)
            .unwrap();
        format!("Some(({salt:?}, {hash:?}))")
    };
    let keluaran = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("pin.rs");
    std::fs::write(
        keluaran,
        format!("pub const PIN: Option<([u8; 16], [u8; 32])> = {isi};\n"),
    )
    .unwrap();
}
