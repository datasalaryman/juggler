import {
  address, appendTransactionMessageInstruction, compileTransaction,
  createSolanaRpc, createTransactionMessage, getBase64EncodedWireTransaction,
  getBase64Encoder, getU64Decoder, pipe, setTransactionMessageFeePayer,
  setTransactionMessageLifetimeUsingBlockhash,
} from '@solana/kit';

// Funded at genesis for unsigned simulations only.
export const payer = address('9xQeWvG816bUx9EPfEZwNRykxqVtvDffqZVYbdZJ1AG');
const rpc = createSolanaRpc('http://127.0.0.1:8899');

export async function simulate(instruction) {
  const { value: lifetime } = await rpc.getLatestBlockhash().send();
  const transaction = pipe(
    createTransactionMessage({ version: 0 }),
    message => setTransactionMessageFeePayer(payer, message),
    message => setTransactionMessageLifetimeUsingBlockhash(lifetime, message),
    message => appendTransactionMessageInstruction(instruction, message),
    compileTransaction,
    getBase64EncodedWireTransaction,
  );
  const { value } = await rpc.simulateTransaction(transaction, {
    encoding: 'base64', sigVerify: false,
  }).send();
  if (value.err) throw new Error(value.logs?.join('\n') || JSON.stringify(value.err));
  const result = value.returnData;
  if (result?.programId !== instruction.programAddress) throw new Error('Missing calculator result');
  return getU64Decoder().decode(getBase64Encoder().encode(result.data[0]));
}
