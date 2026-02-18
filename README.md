# Solana Transfer Substreams 🚀

This project is a **Substreams** module written in Rust. It efficiently extracts **System Program Transfers** (native SOL transfers) from the Solana blockchain.

## 📂 Project Structure

- `proto/transfer.proto`: Defines the output data format (`Transfer` and `Transfers` messages).
- `src/lib.rs`: The main Rust logic that parses blocks, transactions, and instructions.
- `substreams.yaml`: The manifest file defining the package and input/output streams.
- `run.ps1`: A helper PowerShell script to easily run the project.

---

## 🛠️ Prerequisites

1. **Rust**: Installed via `rustup` with `wasm32-unknown-unknown` target.
2. **Substreams CLI**: Installed and available in your PATH.
3. **Substreams API Key**: Get a free key from [Pinax](https://app.pinax.network).

---

## ⚡ How to Run

### 1. navigate to the Project Folder
You must run commands from inside the `solana-transfers` directory:

```powershell
cd solana-transfers
```

### 2. Set your API Token
Replace `server_...` with your actual API key:

```powershell
$env:SUBSTREAMS_API_TOKEN = "server_YOUR_FULL_KEY_HERE"
```

### 3. Run the Helper Script
We have provided a script that handles building and running for you:

```powershell
.\run.ps1
```

**If the script doesn't work, you can run manually:**

```powershell
# 1. Build the WASM binary
cargo build --target wasm32-unknown-unknown --release

# 2. Package the SPKG
substreams pack substreams.yaml

# 3. Run Substreams (Example: Blocks 385870151 - 385870156)
substreams run -e solana.substreams.pinax.network:443 `
  substreams.yaml `
  map_transfers `
  --start-block 385870151 `
  --stop-block 385870157 `
  -o json
```

---

## 📄 Output Format

The output will be a stream of JSON objects, one for each block containing transfers:

```json
{
  "transfers": [
    {
      "from": "SenderWalletAddress...",
      "to": "ReceiverWalletAddress...",
      "amount": 123456789
    },
    ...
  ]
}
```

## 🧠 How it Works

1. **Input**: Receives `sf.solana.type.v1.Block` (full Solana block).
2. **Process**:
   - Iterates through all **Transactions**.
   - Inspects both **Top-Level** and **Inner Instructions**.
   - Checks if Program ID is `11111111111111111111111111111111` (System Program).
   - Checks if Instruction Data starts with `[2, 0, 0, 0]` (Transfer Type).
   - Decodes the **Amount** and **From/To** accounts.
3. **Output**: Returns a `Transfers` Protobuf message containing the list of detected transfers.
