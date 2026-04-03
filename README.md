# ⚡ ZapMate: Supercharged DLMM on Solana 🚀

[![Built with pnpm](https://img.shields.io/badge/built%20with-pnpm-%23CC3534?style=flat)](https://pnpm.io/)
[![Solana Protocol](https://img.shields.io/badge/Solana-2.1.15-%23714dff?style=flat)](https://solana.com/)

> Your tokens go in, better tokens come out. That's science.

ZapMate is a lightning-fast Concentrated Liquidity Market Maker (CLMM) implementation on Solana, powered by the Pinocchio framework. Trade at the speed of thought with the most efficient DEX in the ecosystem.

## ✨ What Makes ZapMate Electric

ZapMate isn't just another DEX—it's a token teleportation station offering:

- 🎯 **Laser-Focused Liquidity** — Position your assets exactly where they'll work hardest
- ⚡ **Speed Demon Swaps** — Blink and you might miss your transaction completing
- 💸 **Fee-Friendly Trading** — Keep more of your assets where they belong: in your wallet
- 📈 **Smart Automations:**
  - 🔄 Hassle-free fee collection
  - 📊 Set-and-forget compounding
  - ⚖️ Intelligent position rebalancing

## 🛠️ Ready to Zap?

**System Requirements:**

- Node.js v18 or newer
- Rust (latest stable release)
- Solana CLI v1.16+
- pnpm 9.1.0

## Clone the repository

```bash
git clone https://github.com/Grrwahrr/sol-clmm.git
cd sol-clmm
```

> 💡 Don't have pnpm yet? Install via node or homebrew

```bash
npm install -g pnpm

# or using home brew:
brew install pnpm
```

## Install dependencies
```bash
pnpm install
```

## Building

Compile the Solana program:

```bash
pnpm programs:build
```

## Testing

Run the test suite:

```bash
pnpm programs:test
```

## Getting Started

### Localnet

```bash
# Start local validator
pnpm validator:start
```

This will create a collection of test tokens and store infos in `test-tokens-localnet.json`.

### Devnet

```bash
# Start local validator
pnpm deploy:devnet
```

This will create a collection of test tokens and store infos in `test-tokens-devnet.json`.

## Additional Project Scripts 📜

This project uses pnpm workspaces with the following key commands:

### Program Development

```bash
# Build Solana programs
pnpm programs:build

# Run program tests
pnpm programs:test

# Clean program artifacts
pnpm programs:clean

# Deploy to Devnet
pnpm deploy:devnet

# Verify Solana toolchain
pnpm solana:check

# Link correct Solana version
pnpm solana:link

# Generate IDLs and clients
pnpm generate

# Generate IDL files only
pnpm generate:idls

# Generate JS clients
pnpm generate:clients

# Generate Rust clients
pnpm generate:clients:rust

# Start local validator
pnpm validator:start

# Restart validator
pnpm validator:restart

# Stop validator
pnpm validator:stop
```
