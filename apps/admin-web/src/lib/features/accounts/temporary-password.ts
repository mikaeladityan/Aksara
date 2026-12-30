// No 0, O, 1, l, or I: the operator reads it aloud or types it from a screen.
const ALPHABET = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
// A byte from here on would make the first characters of the alphabet more likely.
const LIMIT = 256 - (256 % ALPHABET.length);

/** 16 random characters as 4 groups. Browser code. */
export function temporaryPassword(): string {
  let characters = "";
  while (characters.length < 16) {
    for (const byte of crypto.getRandomValues(new Uint8Array(16))) {
      if (byte < LIMIT && characters.length < 16) characters += ALPHABET[byte % ALPHABET.length];
    }
  }
  return characters.match(/.{4}/g)?.join("-") ?? characters;
}

/** A failed answer blanks the password (the server never sends it back). The form keeps what was typed. */
export function keepTypedPassword(data: { password?: string }, typed: string | undefined) {
  data.password = typed ?? "";
}
