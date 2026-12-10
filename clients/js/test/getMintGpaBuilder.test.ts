import { generateSigner, none, some } from '@metaplex-foundation/umi';
import test from 'ava';
import {
  AuthorityType,
  getMintGpaBuilder,
  setAuthority,
} from '@metaplex-foundation/mpl-toolbox';
import { createUmi, createMint } from './_setup';

test('it can fetch mint accounts by mint authority', async (t) => {
  // Given two mint accounts such that
  // one of them has an explicit mint authority.
  const mx = await createUmi();
  const mintAuthority = generateSigner(mx).publicKey;
  const mint = await createMint(mx, { mintAuthority });
  await createMint(mx);

  // When we fetch all mint accounts using this mint authority.
  const mints = await getMintGpaBuilder(mx)
    .whereField('mintAuthority', some(mintAuthority))
    .getDeserialized();

  // Then we got the expected mint account.
  t.deepEqual(mints[0].publicKey, mint.publicKey);
});

test('it does not fetch mint accounts whose mint authority was removed', async (t) => {
  // Given two mint accounts with the same mint authority.
  const mx = await createUmi();
  const mintAuthority = generateSigner(mx);
  const mintA = await createMint(mx, {
    mintAuthority: mintAuthority.publicKey,
  });
  const mintB = await createMint(mx, {
    mintAuthority: mintAuthority.publicKey,
  });

  // And the mint authority of the second one was removed. SPL Token leaves
  // the old key bytes in place, so only the COption tag tells them apart.
  await setAuthority(mx, {
    owned: mintB.publicKey,
    owner: mintAuthority,
    authorityType: AuthorityType.MintTokens,
    newAuthority: none(),
  }).sendAndConfirm(mx);

  // When we fetch all mint accounts using this mint authority.
  const mints = await getMintGpaBuilder(mx)
    .whereField('mintAuthority', some(mintAuthority.publicKey))
    .getDeserialized();

  // Then we only got the mint that still has it.
  t.is(mints.length, 1);
  t.deepEqual(mints[0].publicKey, mintA.publicKey);
});
