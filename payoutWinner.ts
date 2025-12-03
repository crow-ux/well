import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import {
getAssociatedTokenAddress,
} from "@solana/spl-token";
import { getProgram, getProvider } from "./utils";

(async () => {
const provider = getProvider();
const program = getProgram();
const wallet = provider.wallet;

const admin = wallet.publicKey;

// Replace with real mint
const mint = new PublicKey("<YOUR_WINTERWOOF_MINT>");

// Replace with winner from pickWinner.ts
const winnerPubkey = new PublicKey("<WINNER_PUBLIC_KEY>");

// Derive PDAs
const [lotteryPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("lottery"), admin.toBuffer()],
    program.programId
);

const [prizePoolPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("prize_pool"), lotteryPda.toBuffer()],
    program.programId
);

// Winner's ATA for WinterWoof
const winnerTokenAccount = await getAssociatedTokenAddress(
    mint,
    winnerPubkey
);

console.log("Paying out WINTWOOF to:", winnerPubkey.toString());
console.log("Winner ATA:", winnerTokenAccount.toString());

// Set the payout amount (example: 100 tokens)
const amount = new anchor.BN(100);

await program.methods
    .payout(amount)
    .accounts({
        admin: admin,
        lottery: lotteryPda,
        prizePool: prizePoolPda,
        winnerTokenAccount: winnerTokenAccount,
        walletLock: PublicKey.findProgramAddressSync(
            [Buffer.from("lock"), winnerPubkey.toBuffer()],
            program.programId
        )[0],
        mint: mint,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
    })
    .rpc();

console.log("Payout complete!");
})();

