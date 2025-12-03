import * as anchor from "@coral-xyz/anchor";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { getProvider, getProgram } from "./utils";

(async () => {
const provider = getProvider();
const program = getProgram();
const wallet = provider.wallet;

const admin = wallet.publicKey; // assuming admin is running this, change if needed

const [lotteryPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("lottery"), admin.toBuffer()],
    program.programId
);

const [entrantsPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("entrants"), lotteryPda.toBuffer()],
    program.programId
);

console.log("Entering lottery...");
console.log("User:", wallet.publicKey.toString());

await program.methods
    .enterLottery()
    .accounts({
        user: wallet.publicKey,
        lottery: lotteryPda,
        entrants: entrantsPda,
        admin: admin, // SOL entry fee goes to the admin wallet
        systemProgram: SystemProgram.programId,
    })
    .rpc();

console.log("Successfully entered the lottery!");
})();

