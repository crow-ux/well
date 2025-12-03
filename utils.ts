import * as anchor from "@coral-xyz/anchor";
import { Connection, PublicKey, SystemProgram } from "@solana/web3.js";
import { AnchorProvider, Program } from "@coral-xyz/anchor";
import { IDL } from "../target/types/winterwoof_lottery";

export const getProvider = () => {
const connection = new Connection("https://api.devnet.solana.com");
const wallet = anchor.Wallet.local();
return new AnchorProvider(connection, wallet, {});
};

export const getProgram = () => {
const provider = getProvider();
const programId = new PublicKey("<YOUR_PROGRAM_ID>");
return new Program(IDL, programId, provider);
};