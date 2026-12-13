import {
  AccountRole, address, appendTransactionMessageInstruction, compileTransaction,
  createSolanaRpc, createTransactionMessage, getBase64EncodedWireTransaction,
  getTransactionEncoder, pipe, setTransactionMessageFeePayer,
  setTransactionMessageLifetimeUsingBlockhash,
} from '@solana/kit';
import { getWallets } from '@wallet-standard/app';

const rpc = createSolanaRpc('https://api.devnet.solana.com');
const memo = address('MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr');
const chain = 'solana:devnet';
const button = document.querySelector('button');
const picker = document.querySelector('#wallet');
const wrapper = document.querySelector('#wrapper');
const status = document.querySelector('[role=status]');
const registry = getWallets();
let wallets;

function refresh() {
  wallets = registry.get().filter(({ chains, features }) =>
    chains.includes(chain) && features['standard:connect'] &&
    features['solana:signTransaction']?.supportedTransactionVersions.includes(0));
  picker.replaceChildren(...wallets.map(wallet => new Option(wallet.name)));
  picker.hidden = wallets.length < 2;
}
registry.on('register', refresh);
registry.on('unregister', refresh);
refresh();

button.onclick = async () => {
  const wallet = wallets[picker.selectedIndex];
  if (!wallet) {
    status.textContent = 'Install a Solana Wallet Standard wallet with devnet support.';
    return;
  }
  button.disabled = picker.disabled = wrapper.disabled = true;
  try {
    status.textContent = 'Connecting…';
    const { accounts } = await wallet.features['standard:connect'].connect();
    const account = accounts.find(a => a.chains.includes(chain) && a.features.includes('solana:signTransaction'));
    if (!account) throw new Error('No devnet signing account available.');

    const programAddress = wrapper.checked ? address(__HELLO_PROGRAM__) : memo;
    const { value: lifetime } = await rpc.getLatestBlockhash().send();
    const transaction = pipe(
      createTransactionMessage({ version: 0 }),
      message => setTransactionMessageFeePayer(address(account.address), message),
      message => setTransactionMessageLifetimeUsingBlockhash(lifetime, message),
      message => appendTransactionMessageInstruction({
        programAddress,
        accounts: wrapper.checked ? [{ address: memo, role: AccountRole.READONLY }] : [],
        data: new TextEncoder().encode('Hello Solana'),
      }, message),
      compileTransaction,
    );
    status.textContent = 'Simulating on devnet…';
    const { value } = await rpc.simulateTransaction(getBase64EncodedWireTransaction(transaction), {
      encoding: 'base64', sigVerify: false,
    }).send();
    if (value.err) throw new Error(`Simulation failed: ${JSON.stringify(value.err)}`);
    if (!confirm(`Simulation passed. Sign “Hello Solana” on devnet?\nProgram: ${programAddress}\nFee payer: ${account.address}\nNo transfers. Sign only.`)) {
      status.textContent = 'Cancelled.';
      return;
    }
    await wallet.features['solana:signTransaction'].signTransaction({
      account, chain, transaction: getTransactionEncoder().encode(transaction),
    });
    status.textContent = 'Signed successfully. Nothing was sent.';
  } catch (error) {
    status.textContent = error.message;
  } finally {
    button.disabled = picker.disabled = wrapper.disabled = false;
  }
};
