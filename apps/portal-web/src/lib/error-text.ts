import { GENERIC } from "@aksara/web-core/api-error";

export const NOT_FOUND = "Halaman tidak ditemukan";

/** SvelteKit writes its own errors in English. This text replaces that one. */
export const frameworkText = (status: number) => (status === 404 ? NOT_FOUND : GENERIC);
