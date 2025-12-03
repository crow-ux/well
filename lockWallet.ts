import * as anchor from "@coral-xyz/anchor";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { getProgram, getProvider } from "./utils";

(async () => {
const provider = getProvider();
const program = getProgram();
const wallet = provider.wallet;

const admin = wallet.publicKey;

// Replace this with the wallet you want to lock
const walletToLock = new PublicKey("<WALLET_TO_LOCK>");

const [walletLockPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("lock"), walletToLock.toBuffer()],
    program.programId
);

console.log("Locking wallet:", walletToLock.toString());
console.log("Wallet Lock PDA:", walletLockPda.toString());

await program.methods
    .lockWallet()
    .accounts({
        admin: admin,
        walletLock: walletLockPda,
        walletToLock: walletToLock,
        systemProgram: SystemProgram.programId,
    })
    .rpc();

console.log("Wallet locked!");
})();