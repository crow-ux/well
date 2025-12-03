import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { getProgram, getProvider } from "./utils";

(async () => {
const provider = getProvider();
const program = getProgram();
const wallet = provider.wallet;

const admin = wallet.publicKey;

const [lotteryPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("lottery"), admin.toBuffer()],
    program.programId
);

const [entrantsPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("entrants"), lotteryPda.toBuffer()],
    program.programId
);

console.log("Picking a winner...");
console.log("Lottery PDA:", lotteryPda.toString());

const winner = await program.methods
    .pickWinner()
    .accounts({
        admin: admin,
        lottery: lotteryPda,
        entrants: entrantsPda,
    })
    .view();

console.log("Winner selected:", winner.toString());
})();

