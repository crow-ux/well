import * as anchor from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { getProvider, getProgram } from "./utils";

(async () => {
const provider = getProvider();
const program = getProgram();
const wallet = provider.wallet;

const admin = wallet.publicKey;

const [lotteryPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("lottery"), admin.toBuffer()],
    program.programId
);

console.log("Ending lottery...");
console.log("Lottery PDA:", lotteryPda.toString());

await program.methods
    .endLottery()
    .accounts({
        admin: admin,
        lottery: lotteryPda,
    })
    .rpc();

console.log("Lottery successfully ended!");
})();

