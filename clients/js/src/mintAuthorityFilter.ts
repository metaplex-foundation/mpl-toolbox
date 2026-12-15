import { Option, OptionOrNullable, PublicKey } from '@metaplex-foundation/umi';
import {
  Serializer,
  option,
  publicKey as publicKeySerializer,
  u32,
} from '@metaplex-foundation/umi/serializers';

/**
 * Serializer for filtering mints on their `mintAuthority` in
 * `getProgramAccounts` requests.
 *
 * `mintAuthority` is a `COption<Pubkey>` at offset 0: a 4-byte tag followed
 * by 32 key bytes. Agave 4.x RPC nodes treat a `memcmp` filter at offset 0 on
 * the SPL Token and Token-2022 programs as a token-account mint filter and
 * reject it unless it is exactly 32 bytes, so the full 36-byte value can no
 * longer be sent.
 *
 * For `some(authority)`, this sends the tag and the first 28 bytes of the key
 * (32 bytes). Matching 28 bytes of the key is enough in practice to identify
 * the authority. `none()` still sends the full 36 bytes: there is no 32-byte
 * filter that identifies it, because SPL Token leaves the old key bytes in
 * place when an authority is removed.
 *
 * Reading the field (for example with `sliceField`) uses the full 36 bytes.
 */
export function mintAuthorityFilterSerializer(): Serializer<
  OptionOrNullable<PublicKey>,
  Option<PublicKey>
> {
  const full = option(publicKeySerializer(), { prefix: u32(), fixed: true });
  return {
    ...full,
    serialize: (value: OptionOrNullable<PublicKey>) => {
      const bytes = full.serialize(value);
      return bytes[0] === 1 ? bytes.slice(0, 32) : bytes;
    },
  };
}
