# Manajemen Portofolio Proyek dan Redmine

*Dua model isu yang dapat dikonfigurasi, dan letak perbedaannya.*

**Dasar perbandingan.** Kolom Redmine pada tabel di bawah diperiksa pada 5 November 2026 terhadap dokumentasi Redmine sendiri: [peran dan izin](https://www.redmine.org/projects/redmine/wiki/RedmineRoles), [pengaturan pelacakan isu](https://www.redmine.org/projects/redmine/wiki/RedmineIssueTrackingSetup), dan [pengaturan proyek](https://www.redmine.org/projects/redmine/wiki/RedmineProjectSettings). Redmine tidak dipasang atau dijalankan, dan sisa halaman ini adalah deskripsi umum. Produk tidak diberi skor. Pernyataan tentang proyek ini diambil dari repositorinya.

## Tentang Redmine

Pelacak proyek sumber terbuka yang sudah lama berdiri dan dapat dikonfigurasi, tempat organisasi menentukan jenis isu, status, bidang khusus, dan peran.

## Kapan Redmine mungkin lebih cocok

- Peran perlu mengatur lebih dari tindakan pada isu, seperti catatan, pengamat, kueri tersimpan, dan isu mana yang dapat dilihat anggota
- Anggota proyek, bukan hanya administrator, perlu mengelola anggota dan pelacak proyek mereka sendiri
- Grup perlu memegang peran, atau aturan bidang perlu mencakup bidang khusus
- Dibutuhkan riwayat produksi yang panjang dan ekosistem plugin yang besar

## Kapan proyek ini mungkin lebih cocok

- Dibutuhkan jenis isu, status, peran, dan aturan bidang di samping register portofolio
- Dibutuhkan tampilan portofolio, jalur kritis, nilai yang diperoleh, dan tata kelola
- Dibutuhkan pencocokan duplikat yang dapat dijelaskan

## Perbandingan konfigurasi isu

| Konsep | Redmine | Proyek ini |
| --- | --- | --- |
| Jenis isu | Pelacak, yang ditentukan oleh administrator. Setiap proyek memilih yang dipakainya, dan anggota proyek yang berizin dapat melakukan pemilihan itu | Jenis isu, yang ditentukan oleh administrator untuk seluruh penerapan. Administrator dapat membatasi sebuah rencana pada sebagian di antaranya. Sebuah jenis dipensiunkan, tidak pernah dihapus |
| Status | Daftar status bersama. Lebih dari satu dapat ditandai ditutup, dan masing-masing dapat menetapkan persentase selesai | Keadaan sebuah alur kerja. Setiap keadaan menyatakan artinya (belum mulai, aktif, menunggu, atau selesai), dan total serta angka keterlambatan memakai arti itu |
| Peran | Sekumpulan izin bernama atas isu, catatan, pengamat, kueri, dan lainnya. Sebuah peran juga dapat mempersempit isu yang dilihat pemegangnya | Sekumpulan bernama berisi empat izin isu: menambah, mengubah, memindahkan, dan menghapus. Izin hanya dapat mempersempit apa yang diizinkan oleh login seseorang, dan apa yang dapat mereka lihat ditentukan oleh privasi rencana |
| Anggota | Seorang pengguna atau grup memegang satu peran atau lebih pada sebuah proyek, dan izin-izinnya digabungkan | Seseorang memegang satu peran atau lebih pada sebuah rencana, dan izin-izinnya digabungkan. Rencana tidak terpengaruh sampai memiliki anggota pertama. Hanya administrator yang mengubah keanggotaan, dan grup tidak dapat memegang peran |
| Alur kerja | Perubahan status yang diizinkan untuk setiap kombinasi peran dan pelacak | Perpindahan yang diizinkan untuk sebuah alur kerja, masing-masing terbuka bagi siapa saja atau bagi peran bernama. Alur kerja dapat berlaku untuk satu jenis isu, satu rencana, atau keduanya |
| Aturan bidang | Per status, sebuah bidang dapat bersifat hanya-baca atau wajib, untuk setiap peran dan pelacak. Ini mencakup bidang khusus | Per status, satu dari tujuh bidang standar dapat bersifat hanya-baca atau wajib, untuk semua orang atau peran bernama. Bidang khusus tidak tercakup. Administrator tidak terikat oleh hanya-baca |
| Nama terjemahan | Tidak diperiksa untuk perbandingan ini | Sebuah organisasi dapat memberi setiap jenis isu, peran, dan status sebuah nama per bahasa |

## Migrasi

**Tidak ada importir Redmine**. Proyek ini mengadopsi gagasan dari Redmine, tetapi tidak ada kodenya: bidang khusus, modul per rencana, pengamat, dan persetujuan.

## Status proyek

Proyek ini masih berada pada tahap awal, dengan satu pemelihara dan tanpa audit pihak ketiga. Apa saja yang diperlukan untuk penggunaan di produksi, butir demi butir dengan perkiraan untuk masing-masing, ada di halaman [jalan menuju produksi](../../jalan-menuju-produksi/index.md). Proyek ini tidak punya aplikasi seluler dan tidak ada penyuntingan bersama waktu nyata. Lihat [keterbatasan yang diketahui](../../topik/perbandingan/index.md#keterbatasan-yang-diketahui).

Koreksi dapat diajukan sebagai [isu](https://github.com/project-portfolio-management/project-portfolio-management/issues) beserta sumbernya.

Redmine adalah nama produk milik pemiliknya. Proyek ini tidak berafiliasi dengan pemilik produk tersebut dan tidak disahkan olehnya.
