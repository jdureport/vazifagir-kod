<div align="center">
<img src="resources/logo.svg" width="112" height="112" alt="Vazifagir belgisi">

# Vazifagir

Özbekça vazifalar dispetçeri, Windows 10 va 11 uçun
</div>

Vazifagir kompyuterda nima işlayotganini, xotira va protsessorni nima band qilayotganini körsatadi. Interfeysi 2026-yilgi yangi lotin alifbosida.

## Argus asosida / Based on Argus

Vazifagir — [Ray-lea/Argus](https://github.com/Ray-lea/Argus) loyihasining özgartirilgan, norasmiy nusxasi. U Argus mualliflari tomonidan çiqarilmagan va tasdiqlanmagan.

This is a modified, unofficial copy of [Argus](https://github.com/Ray-lea/Argus) by Ray-lea and the Argus contributors, based on commit `d0b2cde`. It is not made or endorsed by them. Changes were made in December 2026 and are listed below.

Özgarişlar (2026-yil dekabr, `d0b2cde` kommiti asosida):

- interfeysga özbek tili qöşildi va boşlanğiç til qilindi;
- «Bugun» va «Kun lentasi» sahifalari, rejimlar va yangi ranglar qöşildi;
- nomi va belgisi almaştirildi, içki nomlar (`argus.exe`, sozlamalar papkasi) saqlandi;
- dasturning öz yangilovçisi, yulduz eslatmasi va hamjamiyat kartoçkalari olib taşlandi;
- Microsoft Store paketi qöşildi (`packaging/msix`). Şu paketda imtiyozli xizmat, yadro sensorlari drayveri, administrator nomidan işga tuşiş va Task Manager örnini bosiş öçirilgan (`crates/argus-core/src/store.rs`).

`docs` papkasi asl loyihaniki va Argus haqida yozilgan.

## Yiğiş

Windows, Rust (MSVC) va Node.js kerak:

```
node scripts/build.mjs
```

Tayyor dastur: `target/release/argus.exe`. Store paketi `.github/workflows/dokon.yml` orqali yiğiladi.

## Maxfiylik

[Maxfiylik siyosati / Privacy policy](MAXFIYLIK.md)

## Litsenziya

[AGPL-3.0-or-later](LICENSE), © 2026 Argus contributors, Jamoliddin. Uçinçi tomon komponentlari: [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
