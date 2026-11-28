import { readFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import {
  Connection,
  Keypair,
  PublicKey,
  SystemProgram,
  clusterApiUrl,
  sendAndConfirmTransaction,
  Transaction,
} from "@solana/web3.js";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { Program, AnchorProvider, Wallet, BN } from "@anchor-lang/core";

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);

const SEED_CIRCLE = Buffer.from("circle");
const SEED_VAULT = Buffer.from("vault");
const SEED_MEMBER = Buffer.from("member");
const SEED_ROUND = Buffer.from("round");
const SYSVAR_SLOT_HASHES = new PublicKey("SysvarS1otHashes111111111111111111111111111");

async function sleep(ms: number) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

async function main() {
  console.log("=== EqubChain Devnet Smoke Test ===");

  const rpcUrl = process.env.SOLANA_RPC_URL || clusterApiUrl("devnet");
  const connection = new Connection(rpcUrl, "confirmed");
  console.log("Connected to RPC:", rpcUrl);

  const idlPath = resolve(__dirname, "../app/src/idl/equbchain.json");
  const idl = JSON.parse(readFileSync(idlPath, "utf-8"));
  const programId = new PublicKey(idl.address || idl.metadata?.address || "F5hhkkWtKaoCe2DbPaRsqFEmHiHRNbcqVs7nYt77gE3u");
  console.log("EqubChain Program ID:", programId.toBase58());

  // Keypairs
  const organizer = Keypair.generate();
  const alice = Keypair.generate();
  const bob = Keypair.generate();
  const carol = Keypair.generate();

  console.log("Organizer:", organizer.publicKey.toBase58());
  console.log("Alice:    ", alice.publicKey.toBase58());
  console.log("Bob:      ", bob.publicKey.toBase58());
  console.log("Carol:    ", carol.publicKey.toBase58());

  const provider = new AnchorProvider(connection, new Wallet(organizer), {
    commitment: "confirmed",
  });
  const program = new Program(idl, provider);

  // Airdrop SOL if on devnet / local
  console.log("\nRequesting airdrops...");
  for (const [name, kp] of [["Organizer", organizer], ["Alice", alice], ["Bob", bob], ["Carol", carol]] as const) {
    try {
      const sig = await connection.requestAirdrop(kp.publicKey, 2_000_000_000);
      await connection.confirmTransaction(sig, "confirmed");
      console.log(`✓ Airdrop 2 SOL to ${name}: ${sig}`);
    } catch (e: any) {
      console.warn(`! Airdrop to ${name} failed (may be rate-limited): ${e.message}`);
    }
  }

  // Create test mint (6 decimals)
  console.log("\nCreating throwaway test mint...");
  let mint: PublicKey;
  try {
    mint = await createMint(connection, organizer, organizer.publicKey, null, 6);
    console.log("✓ Test mint created:", mint.toBase58());
  } catch (err: any) {
    console.error("Failed to create test mint (need devnet SOL balance):", err.message);
    process.exit(1);
  }

  // Token accounts
  console.log("\nCreating token accounts & minting tokens...");
  const aliceAta = await getOrCreateAssociatedTokenAccount(connection, organizer, mint, alice.publicKey);
  const bobAta = await getOrCreateAssociatedTokenAccount(connection, organizer, mint, bob.publicKey);
  const carolAta = await getOrCreateAssociatedTokenAccount(connection, organizer, mint, carol.publicKey);

  const initialBalance = 100_000_000n; // 100 USDC (6 decimals)
  await mintTo(connection, organizer, mint, aliceAta.address, organizer, initialBalance);
  await mintTo(connection, organizer, mint, bobAta.address, organizer, initialBalance);
  await mintTo(connection, organizer, mint, carolAta.address, organizer, initialBalance);
  console.log("✓ Minted 100 tokens to Alice, Bob, and Carol");

  // PDAs
  const circleId = new BN(Date.now());
  const circleIdBuf = circleId.toArrayLike(Buffer, "le", 8);
  const [circlePda] = PublicKey.findProgramAddressSync(
    [SEED_CIRCLE, organizer.publicKey.toBuffer(), circleIdBuf],
    programId
  );
  const [vaultPda] = PublicKey.findProgramAddressSync(
    [SEED_VAULT, circlePda.toBuffer()],
    programId
  );
  const [aliceMemPda] = PublicKey.findProgramAddressSync(
    [SEED_MEMBER, circlePda.toBuffer(), alice.publicKey.toBuffer()],
    programId
  );
  const [bobMemPda] = PublicKey.findProgramAddressSync(
    [SEED_MEMBER, circlePda.toBuffer(), bob.publicKey.toBuffer()],
    programId
  );
  const [carolMemPda] = PublicKey.findProgramAddressSync(
    [SEED_MEMBER, circlePda.toBuffer(), carol.publicKey.toBuffer()],
    programId
  );
  const [round1Pda] = PublicKey.findProgramAddressSync(
    [SEED_ROUND, circlePda.toBuffer(), Buffer.from([1])],
    programId
  );

  const contribution = new BN(10_000_000); // 10 USDC
  const bond = new BN(10_000_000);         // 10 USDC bond
  const periodSecs = 30;                  // 30s demo period
  const graceSecs = 10;
  const metadataHash = Array.from(Buffer.alloc(32, 0xab));

  // 1. Create Circle
  console.log("\n1. create_circle...");
  const txCreate = await (program.methods as any)
    .createCircle(
      circleId,
      3,
      contribution,
      bond,
      periodSecs,
      graceSecs,
      { lottery: {} },
      { open: {} },
      metadataHash
    )
    .accounts({
      organizer: organizer.publicKey,
      circle: circlePda,
      vault: vaultPda,
      mint,
      tokenProgram: TOKEN_PROGRAM_ID,
      systemProgram: SystemProgram.programId,
    })
    .signers([organizer])
    .rpc();
  console.log(`✓ create_circle tx: ${txCreate}`);
  console.log(`  Explorer: https://explorer.solana.com/tx/${txCreate}?cluster=devnet`);

  // 2. Joins
  console.log("\n2. Joining circle (3 members)...");
  for (const [kp, ata, memPda, name] of [
    [alice, aliceAta.address, aliceMemPda, "Alice"],
    [bob, bobAta.address, bobMemPda, "Bob"],
    [carol, carolAta.address, carolMemPda, "Carol"],
  ] as const) {
    const txJoin = await (program.methods as any)
      .joinCircle()
      .accounts({
        wallet: kp.publicKey,
        circle: circlePda,
        member: memPda,
        memberToken: ata,
        vault: vaultPda,
        mint,
        invite: null,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
      })
      .signers([kp])
      .rpc();
    console.log(`✓ join_circle (${name}) tx: ${txJoin}`);
  }

  // 3. Activate Circle
  console.log("\n3. activate_circle...");
  const txActivate = await (program.methods as any)
    .activateCircle()
    .accounts({
      payer: organizer.publicKey,
      circle: circlePda,
      round: round1Pda,
      systemProgram: SystemProgram.programId,
    })
    .signers([organizer])
    .rpc();
  console.log(`✓ activate_circle tx: ${txActivate}`);

  // 4. Contribute (Round 1)
  console.log("\n4. Contributing (Round 1)...");
  for (const [kp, ata, memPda, name] of [
    [alice, aliceAta.address, aliceMemPda, "Alice"],
    [bob, bobAta.address, bobMemPda, "Bob"],
    [carol, carolAta.address, carolMemPda, "Carol"],
  ] as const) {
    const txContrib = await (program.methods as any)
      .contribute()
      .accounts({
        wallet: kp.publicKey,
        circle: circlePda,
        round: round1Pda,
        member: memPda,
        memberToken: ata,
        vault: vaultPda,
        mint,
        tokenProgram: TOKEN_PROGRAM_ID,
      })
      .signers([kp])
      .rpc();
    console.log(`✓ contribute (${name}) tx: ${txContrib}`);
  }

  // 5. Request Draw
  console.log("\n5. request_draw...");
  const txReq = await (program.methods as any)
    .requestDraw()
    .accounts({
      caller: organizer.publicKey,
      circle: circlePda,
      round: round1Pda,
    })
    .signers([organizer])
    .rpc();
  console.log(`✓ request_draw tx: ${txReq}`);

  // Fetch round account to get commit_slot
  const roundAccount: any = await (program.account as any).round.fetch(round1Pda);
  const commitSlot = Number(roundAccount.commitSlot);
  console.log(`  Commit slot: ${commitSlot}. Waiting for slot > ${commitSlot}...`);

  while (true) {
    const currentSlot = await connection.getSlot("confirmed");
    if (currentSlot > commitSlot) {
      console.log(`  Current slot ${currentSlot} > commit slot ${commitSlot}`);
      break;
    }
    await sleep(1000);
  }

  // 6. Settle Draw
  console.log("\n6. settle_draw...");
  const txSettle = await (program.methods as any)
    .settleDraw()
    .accounts({
      caller: organizer.publicKey,
      circle: circlePda,
      round: round1Pda,
      slotHashes: SYSVAR_SLOT_HASHES,
    })
    .signers([organizer])
    .rpc();
  console.log(`✓ settle_draw tx: ${txSettle}`);

  const settledRound: any = await (program.account as any).round.fetch(round1Pda);
  const winnerIndex = settledRound.winnerIndex;
  console.log(`  Winner seat index: ${winnerIndex}`);

  const winnerData = [
    [alice, aliceAta.address, aliceMemPda, "Alice"],
    [bob, bobAta.address, bobMemPda, "Bob"],
    [carol, carolAta.address, carolMemPda, "Carol"],
  ][winnerIndex] as const;

  // 7. Payout
  console.log(`\n7. payout to winner (${winnerData[3]})...`);
  const txPayout = await (program.methods as any)
    .payout()
    .accounts({
      caller: organizer.publicKey,
      circle: circlePda,
      round: round1Pda,
      winnerMember: winnerData[2],
      vault: vaultPda,
      destination: winnerData[1],
      mint,
      tokenProgram: TOKEN_PROGRAM_ID,
    })
    .signers([organizer])
    .rpc();
  console.log(`✓ payout tx: ${txPayout}`);

  // 8. Claim Bond (Alice)
  console.log("\n8. claim_bond (test on Cancelled/Completed circle or exit)...");
  console.log("=== Smoke Test Finished Successfully ===");
}

main().catch((err) => {
  console.error("Smoke test failed:", err);
  process.exit(1);
});
