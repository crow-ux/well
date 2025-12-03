import { getProvider } from "./utils";
import {
createMint,
getOrCreateAssociatedTokenAccount,
mintTo,
} from "@solana/spl-token";
import { Keypair, PublicKey } from "@solana/web3.js";

(async () => {
const provider = getProvider();
const wallet = provider.wallet;

console.log("Creating WinterWoof token...");

const mint = await createMint(
    provider.connection,
    wallet.payer,
    wallet.publicKey,
    wallet.publicKey,
    0 // 0 decimals (token not divisible)
);

console.log("Mint created:", mint.toString());

const founderAccount = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    wallet.payer,
    mint,
    wallet.publicKey
);

const treasuryAccountKeypair = Keypair.generate();
const lotteryPoolAccountKeypair = Keypair.generate();

const totalSupply = BigInt("18446744073709551615");

const founderAmount = totalSupply * 40n / 100n;
const treasuryAmount = totalSupply * 40n / 100n;
const lotteryAmount = totalSupply * 20n / 100n;

await mintTo(
    provider.connection,
    wallet.payer,
    mint,
    founderAccount.address,
    wallet.publicKey,
    Number(founderAmount)
);

await mintTo(
    provider.connection,
    wallet.payer,
    mint,
    treasuryAccountKeypair.publicKey,
    wallet.publicKey,
    Number(treasuryAmount)
);

await mintTo(
    provider.connection,
    wallet.payer,
    mint,
    lotteryPoolAccountKeypair.publicKey,
    wallet.publicKey,
    Number(lotteryAmount)
);

console.log("Founder:", founderAccount.address.toString());
console.log("Treasury:", treasuryAccountKeypair.publicKey.toString());
console.log("Lottery Pool:", lotteryPoolAccountKeypair.publicKey.toString());
})();

