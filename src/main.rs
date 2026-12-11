//! Kalkulator tanggal berbahasa Indonesia.
//!
//! Perintah:
//!   kalkulator-tanggal selisih <tanggal1> <tanggal2>
//!   kalkulator-tanggal umur <tanggal-lahir>
//!   kalkulator-tanggal tambah <tanggal> <jumlah-hari>
//!   kalkulator-tanggal kurang <tanggal> <jumlah-hari>
//!   kalkulator-tanggal hari <tanggal>
//!
//! Format tanggal: YYYY-MM-DD, contoh 2026-12-12.

use std::env;
use std::process::exit;
use std::time::{SystemTime, UNIX_EPOCH};

const NAMA_HARI: [&str; 7] = [
    "Kamis", "Jumat", "Sabtu", "Minggu", "Senin", "Selasa", "Rabu",
];

const NAMA_BULAN: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tanggal {
    tahun: i64,
    bulan: u32,
    hari: u32,
}

fn kabisat(tahun: i64) -> bool {
    (tahun % 4 == 0 && tahun % 100 != 0) || tahun % 400 == 0
}

fn hari_dalam_bulan(tahun: i64, bulan: u32) -> u32 {
    match bulan {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if kabisat(tahun) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Jumlah hari sejak 1970-01-01 (algoritma days-from-civil Howard Hinnant).
fn ke_hari_epoch(t: Tanggal) -> i64 {
    let y = if t.bulan <= 2 { t.tahun - 1 } else { t.tahun };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((t.bulan + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + t.hari as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Kebalikan dari ke_hari_epoch.
fn dari_hari_epoch(z: i64) -> Tanggal {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let hari = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let bulan = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let tahun = if bulan <= 2 { y + 1 } else { y };
    Tanggal { tahun, bulan, hari }
}

fn parse_tanggal(s: &str) -> Result<Tanggal, String> {
    let bagian: Vec<&str> = s.split('-').collect();
    if bagian.len() != 3 {
        return Err(format!("format tanggal salah: {s} (pakai YYYY-MM-DD)"));
    }
    let tahun: i64 = bagian[0]
        .parse()
        .map_err(|_| format!("tahun tidak valid: {}", bagian[0]))?;
    let bulan: u32 = bagian[1]
        .parse()
        .map_err(|_| format!("bulan tidak valid: {}", bagian[1]))?;
    let hari: u32 = bagian[2]
        .parse()
        .map_err(|_| format!("hari tidak valid: {}", bagian[2]))?;
    if !(1..=12).contains(&bulan) {
        return Err(format!("bulan harus 1-12, dapat {bulan}"));
    }
    let maks = hari_dalam_bulan(tahun, bulan);
    if hari < 1 || hari > maks {
        return Err(format!(
            "tanggal {hari} tidak ada di {} {tahun} (maksimal {maks})",
            NAMA_BULAN[(bulan - 1) as usize]
        ));
    }
    Ok(Tanggal { tahun, bulan, hari })
}

fn nama_hari(t: Tanggal) -> &'static str {
    // 1970-01-01 adalah hari Kamis, jadi indeks 0 = Kamis.
    let z = ke_hari_epoch(t).rem_euclid(7) as usize;
    NAMA_HARI[z]
}

fn format_panjang(t: Tanggal) -> String {
    format!(
        "{} {} {} {}",
        nama_hari(t),
        t.hari,
        NAMA_BULAN[(t.bulan - 1) as usize],
        t.tahun
    )
}

fn hari_ini() -> Tanggal {
    let detik = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    // Waktu Indonesia Barat = UTC+7.
    dari_hari_epoch((detik + 7 * 3600).div_euclid(86400))
}

fn hitung_umur(lahir: Tanggal, sekarang: Tanggal) -> (i64, i64, i64) {
    let mut tahun = sekarang.tahun - lahir.tahun;
    let mut bulan = sekarang.bulan as i64 - lahir.bulan as i64;
    let mut hari = sekarang.hari as i64 - lahir.hari as i64;
    if hari < 0 {
        bulan -= 1;
        let (bt, bb) = if sekarang.bulan == 1 {
            (sekarang.tahun - 1, 12)
        } else {
            (sekarang.tahun, sekarang.bulan - 1)
        };
        hari += hari_dalam_bulan(bt, bb) as i64;
    }
    if bulan < 0 {
        tahun -= 1;
        bulan += 12;
    }
    (tahun, bulan, hari)
}

fn bantuan() {
    println!("Kalkulator tanggal berbahasa Indonesia");
    println!();
    println!("Cara pakai:");
    println!("  kalkulator-tanggal selisih <tanggal1> <tanggal2>");
    println!("  kalkulator-tanggal umur <tanggal-lahir>");
    println!("  kalkulator-tanggal tambah <tanggal> <jumlah-hari>");
    println!("  kalkulator-tanggal kurang <tanggal> <jumlah-hari>");
    println!("  kalkulator-tanggal hari <tanggal>");
    println!();
    println!("Format tanggal YYYY-MM-DD, contoh:");
    println!("  kalkulator-tanggal selisih 2026-01-01 2026-12-12");
    println!("  kalkulator-tanggal umur 2002-11-27");
    println!("  kalkulator-tanggal tambah 2026-12-12 30");
}

fn ambil_tanggal(arg: Option<&String>) -> Tanggal {
    match arg {
        Some(s) => match parse_tanggal(s) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Salah: {e}");
                exit(1);
            }
        },
        None => {
            eprintln!("Salah: tanggal belum diisi.");
            bantuan();
            exit(1);
        }
    }
}

fn ambil_angka(arg: Option<&String>) -> i64 {
    match arg.and_then(|s| s.parse::<i64>().ok()) {
        Some(n) => n,
        None => {
            eprintln!("Salah: jumlah hari harus berupa angka.");
            exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let perintah = args.get(1).map(|s| s.as_str()).unwrap_or("bantuan");

    match perintah {
        "selisih" => {
            let a = ambil_tanggal(args.get(2));
            let b = ambil_tanggal(args.get(3));
            let selisih = (ke_hari_epoch(b) - ke_hari_epoch(a)).abs();
            println!("{}  ->  {}", format_panjang(a), format_panjang(b));
            println!(
                "Selisih: {selisih} hari ({} minggu {} hari)",
                selisih / 7,
                selisih % 7
            );
        }
        "umur" => {
            let lahir = ambil_tanggal(args.get(2));
            let sekarang = hari_ini();
            if ke_hari_epoch(lahir) > ke_hari_epoch(sekarang) {
                eprintln!("Salah: tanggal lahir masih di masa depan.");
                exit(1);
            }
            let (tahun, bulan, hari) = hitung_umur(lahir, sekarang);
            let total_hari = ke_hari_epoch(sekarang) - ke_hari_epoch(lahir);
            println!("Lahir: {}", format_panjang(lahir));
            println!("Hari ini: {}", format_panjang(sekarang));
            println!("Umur: {tahun} tahun {bulan} bulan {hari} hari");
            println!("Total: {total_hari} hari");
        }
        "tambah" | "kurang" => {
            let t = ambil_tanggal(args.get(2));
            let n = ambil_angka(args.get(3));
            let geser = if perintah == "tambah" { n } else { -n };
            let hasil = dari_hari_epoch(ke_hari_epoch(t) + geser);
            println!("{} {n} hari dari {}", perintah, format_panjang(t));
            println!("Hasil: {}", format_panjang(hasil));
        }
        "hari" => {
            let t = ambil_tanggal(args.get(2));
            println!("{} adalah hari {}", format_panjang(t), nama_hari(t));
        }
        "bantuan" | "--help" | "-h" => bantuan(),
        lain => {
            eprintln!("Perintah tidak dikenal: {lain}");
            bantuan();
            exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(tahun: i64, bulan: u32, hari: u32) -> Tanggal {
        Tanggal { tahun, bulan, hari }
    }

    #[test]
    fn epoch_nol_adalah_1_januari_1970() {
        assert_eq!(ke_hari_epoch(t(1970, 1, 1)), 0);
        assert_eq!(dari_hari_epoch(0), t(1970, 1, 1));
    }

    #[test]
    fn bolak_balik_tanggal() {
        for tanggal in [
            t(2002, 11, 27),
            t(2024, 2, 29),
            t(2026, 12, 12),
            t(1999, 12, 31),
            t(2030, 1, 1),
        ] {
            assert_eq!(dari_hari_epoch(ke_hari_epoch(tanggal)), tanggal);
        }
    }

    #[test]
    fn nama_hari_benar() {
        // 12 Desember 2026 adalah hari Sabtu.
        assert_eq!(nama_hari(t(2026, 12, 12)), "Sabtu");
        // 1 Januari 2026 adalah hari Kamis.
        assert_eq!(nama_hari(t(2026, 1, 1)), "Kamis");
    }

    #[test]
    fn selisih_dan_tambah() {
        let a = t(2026, 12, 12);
        let b = dari_hari_epoch(ke_hari_epoch(a) + 30);
        assert_eq!(b, t(2027, 1, 11));
        assert_eq!(ke_hari_epoch(b) - ke_hari_epoch(a), 30);
    }

    #[test]
    fn umur_benar() {
        // Lahir 27 Nov 2002, pada 12 Des 2026 umur 24 tahun 0 bulan 15 hari.
        assert_eq!(hitung_umur(t(2002, 11, 27), t(2026, 12, 12)), (24, 0, 15));
    }

    #[test]
    fn tanggal_tidak_valid_ditolak() {
        assert!(parse_tanggal("2026-02-29").is_err()); // 2026 bukan kabisat
        assert!(parse_tanggal("2024-02-29").is_ok()); // 2024 kabisat
        assert!(parse_tanggal("12-12-2026").is_err());
        assert!(parse_tanggal("2026-13-01").is_err());
    }
}
