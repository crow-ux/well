import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { getProvider, getProgram } from "./utils";

(async () => {
const provider = getProvider();
const program = getProgram();
const wallet = provider.wallet;

const admin = wallet.publicKey;

// Lottery PDA
const [lotteryPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("lottery"), admin.toBuffer()],
    program.programId
);

console.log("Withdrawing SOL from Lottery PDA:", lotteryPda.toString());

await program.methods
    .withdrawSol()
    .accounts({
        admin: admin,
        lottery: lotteryPda,
        adminSolAccount: admin, // admin receives SOL
    })
    .rpc();

console.log("SOL withdrawn successfully!");
})();