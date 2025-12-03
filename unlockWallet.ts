import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { getProgram, getProvider } from "./utils";

(async () => {
const provider = getProvider();
const program = getProgram();
const wallet = provider.wallet;

const admin = wallet.publicKey;

// Replace with the wallet you previously locked
const unlockedWallet = new PublicKey("<WALLET_TO_UNLOCK>");

const [walletLockPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("lock"), unlockedWallet.toBuffer()],
    program.programId
);

console.log("Unlocking wallet:", unlockedWallet.toString());
console.log("Lock PDA:", walletLockPda.toString());

await program.methods
    .unlockWallet()
    .accounts({
        admin: admin,
        walletLock: walletLockPda,
    })
    .rpc();

console.log("Wallet unlocked!");
})();

