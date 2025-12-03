import * as anchor from "@coral-xyz/anchor";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { getProgram, getProvider } from "./utils";
import { getAssociatedTokenAddress } from "@solana/spl-token";

(async () => {
const provider = getProvider();
const program = getProgram();
const wallet = provider.wallet;

const mint = new PublicKey("<YOUR_WINTERWOOF_MINT>");

const [lotteryPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("lottery"), wallet.publicKey.toBuffer()],
    program.programId
);

const [entrantsPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("entrants"), lotteryPda.toBuffer()],
    program.programId
);

const [prizePoolPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("prize_pool"), lotteryPda.toBuffer()],
    program.programId
);

const entryFee = 0.25 * anchor.web3.LAMPORTS_PER_SOL;
const maxEntries = 500; // you can increase later

console.log("Initializing lottery...");
console.log("Lottery PDA:", lotteryPda.toString());
console.log("Entrants PDA:", entrantsPda.toString());
console.log("Prize Pool PDA:", prizePoolPda.toString());

await program.methods
    .createLottery(
        new anchor.BN(entryFee),
        maxEntries
    )
    .accounts({
        admin: wallet.publicKey,
        lottery: lotteryPda,
        entrants: entrantsPda,
        prizePool: prizePoolPda,
        mint,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
    })
    .rpc();

console.log("Lottery created successfully!");
})();

