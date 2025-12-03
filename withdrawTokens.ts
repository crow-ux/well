import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import {
getAssociatedTokenAddress,
} from "@solana/spl-token";
import { getProvider, getProgram } from "./utils";

(async () => {
const provider = getProvider();
const program = getProgram();
const wallet = provider.wallet;

const admin = wallet.publicKey;

// Replace with your actual mint
const mint = new PublicKey("<YOUR_WINTERWOOF_MINT>");

// Find Lottery PDA
const [lotteryPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("lottery"), admin.toBuffer()],
    program.programId
);

// Find prize pool PDA
const [prizePoolPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("prize_pool"), lotteryPda.toBuffer()],
    program.programId
);

// Admin's ATA for receiving tokens
const adminTokenAccount = await getAssociatedTokenAddress(
    mint,
    admin
);

// Amount to withdraw (example: 100 tokens)
const amount = new anchor.BN(100);

console.log("Withdrawing tokens...");
console.log("From Prize Pool PDA:", prizePoolPda.toString());
console.log("To Admin ATA:", adminTokenAccount.toString());

await program.methods
    .withdrawTokens(amount)
    .accounts({
        admin: admin,
        lottery: lotteryPda,
        prizePool: prizePoolPda,
        adminTokenAccount: adminTokenAccount,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        mint: mint,
    })
    .rpc();

console.log("Tokens withdrawn successfully!");
})();

