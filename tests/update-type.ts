import * as anchor from "@coral-xyz/anchor";
import * as web3 from "@solana/web3.js";
import type { HelloAnchor } from "../target/types/hello_anchor";

describe("Test", () => {  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.HelloAnchor as anchor.Program<HelloAnchor>;
  

  let configPda;
  before(async () => {
    [configPda] = web3.PublicKey.findProgramAddressSync(
      [Buffer.from("sosana-affiliate-pda")],
      program.programId
    );
    // Generate keypair for the new account
  });
  it("Update Pay type", async () => {
    const txHash = await program.methods
      .updatePayType(true)
      .accounts({
        config: configPda,
        owner: program.provider.publicKey,
      })
      .signers([])
      .rpc();
    console.log(`Use 'solana confirm -v ${txHash}' to see the logs`);

    // Confirm transaction
    await program.provider.connection.confirmTransaction(txHash);

    // Check whether the data on-chain is equal to local 'data'
    console.log(`Use 'solana confirm -v ${txHash}' to see the logs`);

    // Confirm transaction
    await program.provider.connection.confirmTransaction(txHash);
  });
});
