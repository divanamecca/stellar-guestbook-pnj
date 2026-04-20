# 📖 Web3 Guestbook — Stellar Soroban Smart Contract

**Web3 Guestbook** - A Decentralized, Tamper-Proof Message Board on the Stellar Blockchain

---

## Project Description

Web3 Guestbook is a decentralized smart contract solution built on the Stellar blockchain using the Soroban SDK. It provides a permanent, immutable platform where anyone can leave a message directly on-chain — no server, no database, no middleman.

Unlike traditional guestbooks where messages can be silently edited or deleted by an administrator, every message written here is permanently recorded on the Stellar blockchain. The contract stores messages as structured data with a unique auto-generated ID, author name, and content, ensuring transparency and data integrity for all participants.

This project was built as a submission for the **Build on Stellar Workshop** by Rise In Indonesia.

---

## Project Vision

- **Decentralizing Communication**: Moving message boards from centralized servers to a global, distributed blockchain
- **Guaranteeing Permanence**: Providing a tamper-proof record of messages that cannot be altered or silently removed by any party
- **Trustless Verification**: Anyone can verify every message on-chain without relying on a company's promise
- **Censorship Resistance**: No single authority can remove or suppress messages once written to the contract
- **Low-Cost Accessibility**: Leveraging Stellar's fast and affordable network to make on-chain messaging practical for everyone

---

## Key Features

### 1. **Leave a Message On-Chain**
- Submit your name and message with a single function call
- Each message is assigned a unique auto-generated ID
- Messages are stored persistently in the contract's instance storage on the Stellar blockchain

### 2. **Read All Messages**
- Retrieve the entire list of messages stored in the contract in one call
- Structured data format (ID, author, content) for easy access and display
- Always reflects the latest blockchain state

### 3. **Transparency & Immutability**
- All messages are publicly visible and verifiable on the blockchain
- No administrator can edit or delete a message once it is written
- Immutable records guaranteed by code, not by company policy

### 4. **Stellar Network Integration**
- Built on the high-speed, low-cost Stellar network
- Uses the modern Soroban Smart Contract SDK written in Rust
- Interoperable with other Stellar-based services and wallets

---

## Contract Details

| Info | Detail |
|---|---|
| Network | Stellar Testnet |
| Contract ID | CDEAF2KWYJE47QVHUUSYRKM2YVTSBBIBSA7UUSFEFCXGMDZAKWE4HXFT |

> Verify the contract on [Stellar Expert Testnet Explorer](https://stellar.expert/explorer/testnet)

---

## Screenshots

### Invoke — Add Message
<img width="1498" height="360" alt="image" src="https://github.com/user-attachments/assets/ed40ce9f-de6e-47bf-be4f-d706cf82500f" />


### Invoke — Get Messages
<img width="1316" height="125" alt="image" src="https://github.com/user-attachments/assets/4dbedd63-91a7-4168-84e5-a7b82db809c9" />

---

## Contract Functions

| Function | Parameters | Description |
|---|---|---|
| `add_message` | `author: String`, `content: String` | Write a new message to the guestbook |
| `get_messages` | — | Retrieve all messages stored in the contract |

---

## Project Structure

```
.
├── contracts/
│   └── guestbook/
│       └── src/
│           └── lib.rs       # Smart contract logic
├── Cargo.toml
└── README.md
```

---

## Getting Started

**1. Build the smart contract**
```bash
stellar contract build
```

**2. Deploy to testnet**
```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/guestbook.wasm \
  --network testnet \
  --source YOUR_WALLET_ALIAS
```

**3. Invoke — Add a message**
```bash
stellar contract invoke \
  --id YOUR_CONTRACT_ID \
  --network testnet \
  --source YOUR_WALLET_ALIAS \
  -- add_message \
  --author "Your Name" \
  --content "Hello from the blockchain!"
```

**4. Invoke — Get all messages**
```bash
stellar contract invoke \
  --id YOUR_CONTRACT_ID \
  --network testnet \
  --source YOUR_WALLET_ALIAS \
  -- get_messages
```

---

## Technical Requirements

- Rust programming language
- Soroban SDK
- Stellar blockchain network (Testnet)

---

## Future Scope

1. **Message Deletion** — Allow authors to delete their own messages using wallet-based ownership verification
2. **Timestamp Display** — Record and display the exact time each message was submitted
3. **Frontend Integration** — Build a web UI using Freighter Wallet to interact with the contract without the CLI
4. **Wallet-Based Identity** — Display the sender's wallet address alongside their name for on-chain verification
5. **Message Reactions** — Allow other users to "like" or react to existing messages stored on-chain

---

**Web3 Guestbook** - Your Words, Permanent on the Blockchain.

