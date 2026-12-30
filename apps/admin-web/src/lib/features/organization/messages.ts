/** API code to UI text (admin-organization ui.md, Messages), for `failForm` and the dialogs. */
export const organizationTexts: Record<string, string> = {
  division_cycle: "Divisi tidak bisa dipindah ke bawah dirinya sendiri.",
  name_taken: "Nama ini sudah dipakai.",
  role_exists: "Jabatan ini sudah ada di divisi tersebut.",
  has_children: "Divisi ini masih punya sub-divisi aktif.",
  has_accounts: "Masih ada akun di jabatan divisi ini. Pindahkan akunnya dulu.",
  in_use: "Data ini masih dipakai, jadi belum bisa dihapus.",
  inactive: "Divisi ini tersembunyi. Tampilkan dulu divisinya.",
  order_stale: "Daftar posisi sudah berubah. Muat ulang lalu susun lagi.",
  limit_reached: "Batas jumlah atau tingkat struktur sudah tercapai.",
  system_record: "Data sistem tidak bisa diubah.",
  // As in admin-accounts.
  stale_version: "Data ini sudah diubah orang lain. Muat ulang untuk melihat data terbaru.",
  invalid_state: "Status data sudah berubah. Muat ulang lalu coba lagi.",
  last_super_admin: "Harus ada minimal satu Super Admin aktif.",
  permission_not_held: "Anda tidak memegang izin ini.",
  missing_prerequisite: "Izin Ubah memerlukan izin Lihat.",
  unknown_key: "Ada izin yang tidak dikenal. Muat ulang halaman, lalu coba lagi.",
};

/** The codes that belong to one field of a form, for `failForm`. */
export const organizationFields: Record<string, string> = {
  name_taken: "name",
  division_cycle: "parent_id",
};

export const organizationToasts = {
  divisionCreated: "Divisi dibuat.",
  divisionSaved: "Divisi disimpan.",
  divisionHidden: "Divisi disembunyikan.",
  divisionShown: "Divisi ditampilkan.",
  divisionDeleted: "Divisi dihapus.",
  positionCreated: "Posisi dibuat.",
  positionSaved: "Posisi disimpan.",
  positionDeleted: "Posisi dihapus.",
  roleCreated: "Jabatan dibuat.",
  roleDeleted: "Jabatan dihapus.",
  orderSaved: "Urutan disimpan.",
  permissionsSaved: "Hak akses disimpan.",
};
