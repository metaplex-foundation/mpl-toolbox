import { Context } from '@metaplex-foundation/umi';
import { getMintGpaBuilder as getGeneratedMintGpaBuilder } from './generated';
import { mintAuthorityFilterSerializer } from './mintAuthorityFilter';

/**
 * The generated `getMintGpaBuilder`, with a `mintAuthority` filter that
 * Agave 4.x RPC nodes accept. See {@link mintAuthorityFilterSerializer}.
 */
export function getMintGpaBuilder(context: Pick<Context, 'rpc' | 'programs'>) {
  const builder = getGeneratedMintGpaBuilder(context);
  return builder.registerFields({
    ...builder.options.fields!,
    mintAuthority: [0, mintAuthorityFilterSerializer()],
  });
}
