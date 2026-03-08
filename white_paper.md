# ZARIX Protocol Whitepaper

**Version 1.03 | March 2026**

---

## Table of Contents

1. [Executive Summary](#1-executive-summary)
2. [Token Specifications](#2-token-specifications)
3. [Token Allocation & Distribution](#3-token-allocation--distribution)
4. [Community-Led Liquidity](#4-community-led-liquidity)
5. [Community-First Token Design](#5-community-first-token-design)
6. [Ecosystem Development Fund](#6-ecosystem-development-fund)
7. [Staking & Liquidity Provider Allocations](#7-staking--liquidity-provider-allocations)
8. [Governance Framework](#8-governance-framework)
9. [On-Chain Treasury Management](#9-on-chain-treasury-management)
10. [Smart Contract Architecture](#10-smart-contract-architecture)
11. [Token Utility](#11-token-utility)
12. [Future Development](#12-future-development)
13. [Technical Appendices](#13-technical-appendices)
14. [Definitions](#14-definitions)
15. [Disclaimers](#15-disclaimers)

---

## 1. Executive Summary

ZARIX is a fixed-supply utility token powering a community-governed ecosystem on the Solana blockchain. The protocol delivers ecosystem utility, community governance, and long-term sustainability through a carefully designed economic model.

**🔒 DECENTRALIZATION FRAMEWORK:**
- All protocol parameter changes require community governance approval
- Program upgrade authority retained during initial launch period for security patches
- Upgrade authority to be transferred to community governance upon protocol maturity
- No emergency powers or proposal cancellation privileges for any individual

### 1.1 Core Specifications

| Attribute | Specification |
|-----------|---------------|
| **Total Supply** | 150,000,000 ZARIX (Fixed, Immutable) |
| **Community Airdrop** | 30,000,000 ZARIX (20%) - Verified Distribution |
| **Treasury Fund** | 20,000,000 ZARIX (13.33%) - Ecosystem Development + Partnerships |
| **Network Participation Pool** | 100,000,000 ZARIX (66.67%) |
| **Blockchain** | Solana (SPL Token Standard) |
| **Governance Model** | Community-Controlled |
| **Upgrade Authority** | Deployer (Launch Phase) → Community Governance (Post-Maturity) |

### 1.2 Key Features

| Feature | Description |
|---------|-------------|
| **Community Governance** | All protocol parameter changes require community vote |
| **Phased Decentralization** | Upgrade authority transfers to community governance upon protocol maturity |
| **Fixed Supply Economics** | Total supply permanently capped at 150,000,000 ZARIX |
| **Unminted Treasury** | 20M treasury tokens remain unminted until governance-approved release |
| **Extended Distribution** | Network participation allocations distributed over ~88+ years |
| **On-Chain Transparency** | All allocations and fund movements verifiable on-chain |
| **Community Airdrop** | 30M tokens distributed to verified eligible wallets |
| **Community-Led Liquidity** | Liquidity provided by token holders, not protocol |

### 1.3 Token Functions

| Function | Description |
|----------|-------------|
| **Governance Access** | Required for participation in protocol governance and voting |
| **Staking Allocations** | Receive network participation allocations by staking and contributing to governance |
| **Voting Rights** | Enables voting on protocol parameters and ecosystem decisions |
| **Liquidity Provision** | Staking and liquidity provision allocations distributed from fixed, pre-allocated pool |

### 1.4 Participation-Based Design

The ZARIX token is designed for active participation within the ecosystem:

- Tokens are **airdropped** to community members for immediate governance participation
- Tokens are **staked** for governance participation and voting rights
- Tokens are **locked** to receive network participation allocations
- Tokens are **provided** as liquidity by community members to support ecosystem trading
- The ecosystem is structured around **active participation** by token holders

---

## 2. Token Specifications

### 2.1 Technical Parameters

| Parameter | Value |
|-----------|-------|
| **Token Name** | ZARIX |
| **Token Symbol** | ZARIX |
| **Blockchain** | Solana |
| **Token Standard** | SPL Token |
| **Decimals** | 9 |
| **Total Supply** | 150,000,000 |
| **Mint Authority** | Treasury Program PDA |
| **Freeze Authority** | Permanently Renounced |

### 2.2 Immutability Guarantees

| Parameter | Status | Implication |
|-----------|--------|-------------|
| **Total Supply** | Immutable | Cannot exceed 150,000,000 tokens |
| **Mint Authority** | Treasury Program PDA | Only treasury tokens can be minted via governance |
| **Freeze Authority** | Permanently Renounced | No account can be frozen |
| **Treasury Cap** | Immutable | Cannot mint beyond 20M treasury allocation |

### 2.3 Smart Contract Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                        ZARIX PROTOCOL                                │
├─────────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  ┌─────────┐ │
│  │ Token Mint   │  │ Staking      │  │ Governance   │  │ LP      │ │
│  │ (Treasury)   │  │ Program      │  │ Program      │  │ Gauge   │ │
│  └──────────────┘  └──────────────┘  └──────────────┘  └─────────┘ │
│          │                │                 │               │       │
│          ▼                ▼                 ▼               ▼       │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │                    PDA VAULT SYSTEM                           │  │
│  │  ┌────────────┐ ┌────────────┐ ┌────────────┐               │  │
│  │  │ Treasury   │ │ Staker     │ │ LP Alloc.  │               │  │
│  │  │ (20M)      │ │ Pool (75%) │ │ Pool (25%) │               │  │
│  │  └────────────┘ └────────────┘ └────────────┘               │  │
│  └──────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
```

**Treasury Management (20M ZARIX):**
- **Ecosystem Development Fund (10M):** Monthly cap 0-100K, governance-adjustable
- **Partnership Budget (10M):** Per-deal governance vote required

**Dual Allocation Distribution:**
- **Staker Pool (75%):** Distributes 15,000 ZARIX/day to governance stakers
- **LP Allocation Pool (25%):** Distributes 5,000 ZARIX/day to liquidity providers via gauge

### 2.4 PDA Vault Security

Program Derived Address (PDA) vaults provide cryptographic security guarantees:

| Feature | Description |
|---------|-------------|
| **No Private Keys** | Vault addresses are mathematically derived |
| **Programmatic Access** | Funds move exclusively through audited smart contract logic |
| **Governance-Controlled** | Critical vault operations require 80% supermajority approval |
| **Timelock Protection** | Configurable delay between approval and execution |
| **Governance-Secured Execution** | Operations execute through governance approval with replay protection |

---

## 3. Token Allocation & Distribution

### 3.1 Total Supply Distribution

| Category | Tokens | % of Supply | Status |
|----------|--------|-------------|--------|
| **Community Airdrop** | 30,000,000 | 20% | On-Demand Mint (Backend-Verified) |
| **Treasury Fund** | 20,000,000 | 13.33% | Unminted - Governance Controlled |
| ├─ Ecosystem Development Fund | 10,000,000 | 6.67% | Monthly cap 0-100K, auto-release |
| └─ Partnership Budget | 10,000,000 | 6.67% | Per-deal governance vote |
| **Network Participation Pool** | 100,000,000 | 66.67% | Staking Distribution |
| **TOTAL** | **150,000,000** | **100%** | **Immutably Fixed** |

### 3.2 Distribution Timeline

```
Year 0 ──────────────────────────────────────────────────────► Year 88+
│
├── Launch: 30M Community Airdrop (90-day claim window)
│   └── On-demand minting - unclaimed tokens never minted (effectively burned)
│
├── Treasury Fund (20M - Unminted):
│   ├── Ecosystem Dev: Monthly claims within cap (0-100K adjustable)
│   │   └── Minted on-demand to developer address
│   └── Partnerships: Minted per governance vote + auto-lock
│
├── Years 0-88: Staker Allocations (15,000/day → halving → 1,875/day)
│
└── Years 0-88: LP Allocations (5,000/day → halving → 625/day)
```

### 3.3 Community Airdrop Distribution

The 30M Community Airdrop is distributed using a backend-verified eligibility model with Ed25519 cryptographic signature authorization. Each claim is individually verified and signed in real-time.

#### 3.3.1 Allocation Tiers

| Tier | SOL Balance Required | Allocation per Wallet | Label |
|------|---------------------|----------------------|-------|
| **Tier 1** | ≥ 0.01 SOL | 10,000 ZARIX | Bronze |
| **Tier 2** | ≥ 0.25 SOL | 25,000 ZARIX | Silver |
| **Tier 3** | ≥ 0.50 SOL | 50,000 ZARIX | Gold |
| **Tier 4** | ≥ 1.00 SOL | 100,000 ZARIX | Diamond |

Tier assignments are fixed on-chain per tier. The backend determines which tier each wallet qualifies for based on eligibility assessment.

#### 3.3.2 Eligibility Requirements

| Requirement | Description |
|-------------|-------------|
| **Minimum Wallet Age** | 90 days (wallet must exist for at least 90 days) |
| **Minimum Score** | 60/100 (based on wallet activity analysis) |
| **SOL Balance** | Must meet tier threshold at time of claim |
| **One Claim Per Wallet** | Each wallet can only claim once |

#### 3.3.3 Scoring Criteria

The backend verification service evaluates wallets based on multiple factors to identify genuine Solana ecosystem participants while filtering out bots and sybil attacks.

**Positive Factors (increase score):**
- Wallet funding source (CEX-funded wallets indicate real users)
- Wallet age and consistent activity history
- Genuine DeFi participation (swaps, lending, staking)
- NFT ownership and trading activity
- On-chain identity verification

**Negative Factors (decrease score):**
- Sybil cluster patterns (wallets funded from same source)
- Automated/bot-like transaction patterns
- Mass wallet activation during airdrop announcements
- Dormant wallets suddenly reactivated
- Lack of organic ecosystem interaction

> **Note:** Exact scoring weights and thresholds are kept confidential to prevent gaming of the system. The algorithm is designed to identify genuine long-term Solana ecosystem participants.

#### 3.3.4 Verification Model

Eligibility is assessed in real-time by the backend verification service. Upon passing the requirements above, the service issues a cryptographically signed authorization that the on-chain program validates.

| Component | Description |
|-----------|-------------|
| **Verification Model** | Ed25519 backend-signed authorization |
| **Eligibility Assessment** | Real-time evaluation by backend service |
| **Anti-Sybil Measures** | Behavioral analysis, activity scoring, cluster detection |
| **One Claim Per Wallet** | Enforced on-chain via claim record PDA |
| **Signature Expiry** | Each authorization includes a time-bound expiry |

#### 3.3.5 Claim Process

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    AIRDROP CLAIM PROCESS                                 │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  1. Connect Wallet                                                      │
│          │                                                               │
│          ▼                                                               │
│  2. Backend Eligibility Verification                                    │
│     (wallet age, activity, SOL balance, anti-sybil scoring)             │
│          │                                                               │
│          ▼                                                               │
│  3. Tier Assignment + Ed25519 Signature Issued                          │
│     (program_id + claimer + tier + amount + expiry signed by authority)  │
│          │                                                               │
│          ▼                                                               │
│  4. On-Chain Claim Transaction                                          │
│     (Ed25519 precompile verifies signature before program execution)    │
│          │                                                               │
│          ▼                                                               │
│  5. Tokens Minted Directly to Wallet                                    │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

#### 3.3.6 Signature Security Model

| Parameter | Value |
|-----------|-------|
| **Signing Algorithm** | Ed25519 |
| **Message Format** | `program_id (32B) + claimer (32B) + tier (1B) + amount (8B) + expiry_ts (8B)` |
| **Verification** | Solana Ed25519 precompile (native instruction) |
| **Authority** | Backend signing key set at airdrop initialization |
| **Domain Separation** | Program ID bound — signatures are non-transferable across programs |

#### 3.3.7 Claim Window

| Parameter | Value |
|-----------|-------|
| **Duration** | 90 days from launch |
| **Unclaimed Tokens** | Never minted (effectively burned) |
| **Extension** | Not possible (immutable) |

### 3.4 Distribution Design

| Mechanism | Description |
|-----------|-------------|
| **No Founder Allocation** | Zero tokens allocated to founders |
| **Community Airdrop** | 30M tokens distributed to backend-verified eligible wallets via on-demand minting |
| **Unclaimed = Burned** | Unclaimed airdrop tokens are never minted (effectively burned) |
| **Unminted Treasury** | 20M treasury tokens cannot be accessed until governance approval |
| **Community Distribution** | Network Participation Pool (66.67%) distributed to active ecosystem participants |
| **Governance Control** | All treasury releases require governance approval |
| **Decentralized Ownership** | No single entity controls majority of circulating supply |
| **Community-Led Liquidity** | Liquidity provided by token holders on DEXs, not by protocol |

---

## 4. Community-Led Liquidity

### 4.1 Decentralized Liquidity Model

ZARIX implements a fully community-led liquidity model. The protocol does not provide or control any liquidity pools.

| Aspect | Description |
|--------|-------------|
| **Protocol Liquidity** | None - Protocol does not provide liquidity |
| **Community Liquidity** | Token holders provide liquidity on DEXs at their discretion |
| **Supported Platforms** | Raydium, Orca, and other Solana DEXs |
| **LP Allocations** | Community liquidity providers receive LP allocations from Network Participation Pool |

**Community-Led Approach:**
- Token holders independently create and manage liquidity pools
- No protocol-controlled liquidity means no centralized market influence
- Community decides which trading pairs to support
- LP allocation gauge system distributes allocations to community liquidity providers

### 4.2 Community Genesis Phase

Upon protocol launch, ZARIX enters a Community Genesis Phase where all market infrastructure is created organically by the community.

#### 4.2.1 Genesis Timeline

| Phase | Description |
|-------|-------------|
| **Token Distribution** | Eligible wallets claim ZARIX tokens via community airdrop |
| **Staking Activation** | Token holders stake ZARIX to participate in governance and receive allocations |
| **Market Creation** | Community members voluntarily create liquidity pools on supported DEXs |
| **Gauge Authorization** | Governance proposals authorize LP gauges for community-created pools |
| **Ecosystem Growth** | Organic expansion driven by community participation |

#### 4.2.2 Price Discovery

ZARIX implements a fully decentralized price discovery mechanism:

| Aspect | Description |
|--------|-------------|
| **Price Setting** | 100% community-driven; protocol does not set, suggest, or influence token pricing |
| **Initial Price** | Determined by the first community member(s) who create liquidity pools |
| **Market Dynamics** | Supply and demand within community-created pools determine ongoing price |
| **Protocol Neutrality** | Protocol infrastructure is price-agnostic and does not favor any price level |

**Important:** The protocol does not guarantee, imply, or suggest any token value. All market pricing is the result of voluntary community activity on third-party decentralized exchanges.

#### 4.2.3 First Mover Dynamics

The Community Genesis Phase creates equal opportunity for all participants:

| Principle | Description |
|-----------|-------------|
| **Equal Access** | All eligible wallets can claim tokens simultaneously upon launch |
| **Voluntary Participation** | Creating pools, staking, and governance participation are optional |
| **Allocation Mechanics** | Staking and LP allocations are distributed pro-rata based on participation at the time of distribution |
| **No Insider Advantage** | Zero founder allocation ensures no pre-existing token holdings |

### 4.3 LP Allocation Distribution

The protocol distributes LP allocations from the Network Participation Pool to liquidity providers:

| Feature | Description |
|---------|-------------|
| **Daily LP Allocation** | 5,000 ZARIX/day (25% of daily distribution) |
| **Eligible Pools** | Community-created pools authorized via governance |
| **Distribution** | Pro-rata based on LP token stake in gauge contracts |
| **Lock Multipliers** | Allocation weight adjusts based on LP lock duration (up to 2.0x) |

### 4.4 Partnership Budget (10,000,000 ZARIX - Unminted)

| Feature | Description |
|---------|-------------|
| **Initial State** | Unminted - No tokens in circulation |
| **Minting Process** | Governance vote via `ApprovePartnership` proposal |
| **Lock Mechanism** | Optional lock period (0 to any duration) specified per deal |
| **Vote Requirements** | 80% supermajority + 100 minimum voters + 48-hour timelock (Critical category) |
| **Transparency** | All minting events recorded on-chain with purpose hash |

This reserve supports ecosystem expansion through community-approved initiatives:

- **Exchange Listings:** Meeting liquidity requirements for centralized exchange integrations
- **Strategic Partnerships:** Integration support with complementary protocols

**Community Control:** All Partnership Budget releases require governance approval. The development entity or any individual cannot unilaterally access these funds. Each release requires:

1. Partnership proposal submitted with: amount, recipient, lock_duration_days, purpose_hash
2. Community review period (proposal publicly visible)
3. Governance vote (80% supermajority required, 100 minimum unique voters)
4. 48-hour timelock after vote passes
5. Upon execution: Tokens minted directly to recipient (or locked if lock_duration > 0)
6. If locked: Recipient can claim after lock period expires

**Important:** Partnership Budget releases are recorded on-chain with purpose documentation. The community retains full control over these funds through governance voting.

---

## 5. Community-First Token Design

### 5.1 Zero Founder Allocation

ZARIX implements a zero founder allocation model, ensuring community ownership from launch.

| Parameter | Value |
|-----------|-------|
| **Founder Token Allocation** | 0 ZARIX (0%) |
| **Founder Voting Power** | None |
| **Protocol Control** | 100% Community Governed |

### 5.2 Design Philosophy

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    COMMUNITY-FIRST MODEL                                 │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  ┌──────────────────────────────────────────────────────────────────┐   │
│  │                    TOKEN DISTRIBUTION                             │   │
│  │  ┌────────────────────────────────────────────────────────────┐  │   │
│  │  │ ✅ 100% tokens allocated to ecosystem                      │  │   │
│  │  │ ✅ No insider allocations                                  │  │   │
│  │  │ ✅ No founder vesting schedules                            │  │   │
│  │  │ ✅ Complete transparency from launch                       │  │   │
│  │  └────────────────────────────────────────────────────────────┘  │   │
│  └──────────────────────────────────────────────────────────────────┘   │
│                                                                          │
│  All governance decisions made by community stakers                      │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

### 5.3 Design Characteristics

| Characteristic | Description |
|----------------|-------------|
| **Decentralization** | No concentrated ownership by insiders |
| **Transparency** | Complete visibility of all protocol operations |
| **Fair Distribution** | All participants obtain tokens through community airdrop, staking allocations, or community-created markets |
| **Community Alignment** | Protocol governance determined by community stakeholders |
| **Governance Integrity** | No founder voting power influencing decisions |

### 5.4 Protocol Independence

The ZARIX protocol operates independently:

- Protocol continues operating via community governance
- Protocol operations can be assumed by community-elected representatives
- All token distribution happens through transparent mechanisms
- Ecosystem Development Fund supports development without founder token dependency

---

## 6. Ecosystem Development Fund (Treasury Management)

### 6.1 Purpose

The Ecosystem Development Fund supports ongoing protocol development, marketing, community growth, and operational expenses through a flexible monthly cap model with governance oversight. All 20M treasury tokens remain unminted until approved.

### 6.2 Treasury Structure

| Parameter | Value |
|-----------|-------|
| **Total Treasury Allocation** | 20,000,000 ZARIX (Unminted) |
| **Ecosystem Development Fund** | 10,000,000 ZARIX |
| **Partnership Budget** | 10,000,000 ZARIX |
| **Initial State** | All tokens unminted |

### 6.3 Ecosystem Development Fund - Flexible Monthly Cap Model

| Parameter | Value |
|-----------|-------|
| **Total Allocation** | 10,000,000 ZARIX |
| **Default Monthly Cap** | 83,333 ZARIX |
| **Adjustable Range** | 0 - 100,000 ZARIX per month |
| **Release Duration** | 120 Months (10 Years) at default cap |
| **Release Mechanism** | Team claims within cap, tokens minted on-demand |

**Operational Framework:**

1. **Automated Release (Default)**
   - Team claims up to current monthly cap without vote
   - Tokens minted directly to designated developer address
   - Automatic and predictable funding

2. **Governance Cap Adjustment**
   - Community can vote to change monthly cap (0-100K range)
   - 60% approval + 48-hour timelock required
   - Takes effect from next claim period

3. **Emergency Controls**
   - Set cap to 0 = Pause all ecosystem dev releases
   - Requires 80% supermajority for emergency pause
   - Community can resume with 60% vote

### 6.4 Ecosystem Development Monthly Cap Scenarios

| Scenario | Monthly Cap | Runway | Application |
|----------|-------------|--------|-------------|
| **High Activity** | 100,000 ZARIX | 8.3 years | Scaling team, rapid development |
| **Normal Activity** | 83,333 ZARIX | 10 years | Default sustainable rate |
| **Conservative** | 50,000 ZARIX | 16.6 years | Market preservation |
| **Minimal** | 25,000 ZARIX | 33.3 years | Maintenance mode |
| **Emergency Pause** | 0 ZARIX | Infinite | Operational halt |

### 6.5 Designated Uses

| Category | Description |
|----------|-------------|
| **Protocol Development** | Maintenance, upgrades, and security improvements |
| **Marketing & Growth** | Brand awareness, campaigns, and ecosystem expansion |
| **Security Audits** | Professional third-party audits and bug bounty programs |
| **Community Initiatives** | Educational resources and community programs |
| **Infrastructure** | Servers, APIs, and monitoring systems |
| **Business Operations** | Legal, compliance, and administrative activities |

### 6.6 Protocol Development Entity

The Ecosystem Development Fund supports the entity responsible for protocol development and maintenance:

| Aspect | Description |
|--------|-------------|
| **Development Entity** | ZARIX PROTOCOL INC. (Sociedad Anonima, Republic of Panama) |
| **Mercantile Folio** | 155780464 |
| **RUC** | 155780464-2-2026 |
| **Date of Registration** | 27 Feb 2026 |
| **Registered Domicile** | CALLE 55 ESTE, EDIFICIO SL55, PISO 21, OFICINA 3, PROVINCIA PANAMA |
| **Developer Address** | Pre-designated wallet for receiving ecosystem development funds, published on-chain |
| **Address Change** | Requires 80% supermajority + 48-hour timelock via governance |
| **Transparency** | Every fund claim transaction publicly visible on-chain |
| **Accountability** | Development progress updates published through official channels |

**Important:** The development entity receives no token allocation at launch. All development funding comes exclusively from the Ecosystem Development Fund (10M ZARIX) via the governance-approved monthly cap system. The entity has no special protocol privileges beyond receiving approved development funds.

---

## 7. Staking & Liquidity Provider Allocations

### 7.1 Network Participation Pool

| Parameter | Value |
|-----------|-------|
| **Total Pool** | 100,000,000 ZARIX |
| **Distribution Method** | Dual-stream allocations (Staking + Liquidity Provision) |
| **Distribution Schedule** | Halving every 730 days |
| **Estimated Full Distribution** | ~88 Years |

All allocations are distributed from a fixed, pre-allocated pool of tokens to active ecosystem participants who contribute to network governance (staking) and trading infrastructure (liquidity provision).

#### 7.1.1 Staking Features

| Feature | Specification |
|---------|---------------|
| **Minimum Lock** | 1 Year (365 Days) |
| **Maximum Lock** | 7 Years (2,555 Days) |
| **Voting Power** | 1.0x to 4.0x based on lock duration |
| **Partial Unstake** | Available for 3+ year locks after Month 12 |
| **Monthly Limit** | Remaining Stake ÷ Remaining Months |
| **Allocation Accrual** | Up to 10 years after lock expiration |
| **Principal Protection** | Available for unstake after lock period |

### 7.2 Dual Distribution System

| Distribution Stream | Daily Allocation (Phase A) | Purpose |
|---------------------|---------------------------|---------|
| **Staker Allocations** | 15,000 ZARIX (75%) | Distributed to governance participants who lock tokens |
| **LP Allocations** | 5,000 ZARIX (25%) | Distributed to liquidity providers supporting ecosystem trading |
| **Total Daily** | 20,000 ZARIX (100%) | Combined network participation allocations |

*The distribution ratio between stakers and LPs is community-controlled via governance (requires 80% supermajority). Total daily allocation (20,000 ZARIX) is fixed. The community can adjust the staker percentage between 50-75%, which changes how future daily allocations are split between the two streams.*

### 7.3 Distribution Schedule

| Phase | Time Window | Stakers/Day | LPs/Day | Total/Day | Annual Total | Cumulative |
|-------|-------------|-------------|---------|-----------|--------------|------------|
| Phase A | Year 0-2 | 15,000 | 5,000 | 20,000 | 7,300,000 | 14,600,000 |
| Phase B | Year 2-4 | 7,500 | 2,500 | 10,000 | 3,650,000 | 21,900,000 |
| Phase C | Year 4-6 | 3,750 | 1,250 | 5,000 | 1,825,000 | 25,550,000 |
| Phase D | Year 6-8 | 1,875 | 625 | 2,500 | 912,500 | 27,375,000 |
| Phase E+ | Year 8+ | 1,875 | 625 | 2,500 | 912,500 | Until pool exhausted |

*Phase E+ continues approximately 80 years until the remaining tokens are fully distributed from the Network Participation Pool.*

### 7.4 Staker Allocations (15,000 ZARIX/Day in Phase A)

| Parameter | Value |
|-----------|-------|
| **Phase A Daily Allocation** | 15,000 ZARIX |
| **Distribution Basis** | Pro-rata based on staked amount |
| **Eligibility** | Active stake with minimum 1-year lock |
| **Claim Frequency** | Allocations accrue continuously, claimable anytime |

**Staker Allocation Calculation:**
```
Your Daily Allocation = (Your Staked Amount ÷ Total Staked Amount) × Daily Staker Pool
```

*See Appendix B.1 for detailed calculation examples.*

#### 7.4.1 Allocation Accrual Cap (10-Year Maximum)

To ensure long-term sustainability, ZARIX implements a 10-year allocation accrual cap:

| Parameter | Value |
|-----------|-------|
| **Maximum Allocation Accrual Period** | 10 Years after lock period ends |
| **Purpose** | Prevents inactive stakes from accumulating allocations indefinitely |

**Timeline:**

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    ALLOCATION ACCRUAL TIMELINE                           │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  Year 0        Year 1          Year 11         Year 20+                 │
│    │             │                │               │                      │
│    ▼             ▼                ▼               ▼                      │
│  Stake      Lock Ends      Accrual Stops    Principal Still             │
│  Created    Allocations    (10 years        Unstakable                  │
│             Continue       after lock)      (No New Alloc.)             │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

**Example (1-Year Lock):**
- User stakes for 1 year (lock period)
- Lock ends: Year 1
- Allocations continue accruing: Years 1-11 (10 years after lock)
- After Year 11: Allocation accrual stops
- Principal: Unstakable after Year 1

### 7.5 Liquidity Provider Allocations (5,000 ZARIX/Day in Phase A)

LP allocations are distributed to participants who provide liquidity to ZARIX trading pools:

| Parameter | Value |
|-----------|-------|
| **Phase A Daily Allocation** | 5,000 ZARIX |
| **Eligible Pools** | Community-created pools authorized via governance |
| **Distribution Basis** | Pro-rata based on LP token stake in gauge contracts |
| **Mechanism** | Deposit LP tokens into ZARIX Gauge to receive allocations |

#### 7.5.1 LP Allocation Flow

```
┌─────────────────────────────────────────────────────────────────────┐
│                    LP ALLOCATION FLOW                                │
├─────────────────────────────────────────────────────────────────────┤
│                                                                      │
│  1. Community member creates a liquidity pool on a supported DEX    │
│                         │                                            │
│                         ▼                                            │
│  2. Governance authorizes LP gauge for the pool                     │
│                         │                                            │
│                         ▼                                            │
│  3. User deposits ZARIX + paired token into the community pool      │
│                         │                                            │
│                         ▼                                            │
│  4. User receives LP Tokens (proof of liquidity share)              │
│                         │                                            │
│                         ▼                                            │
│  5. User stakes LP Tokens in authorized ZARIX LP Gauge              │
│                         │                                            │
│                         ▼                                            │
│  6. Gauge distributes daily ZARIX allocations pro-rata              │
│                         │                                            │
│                         ▼                                            │
│  7. User claims ZARIX allocations (while LP tokens remain staked)   │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

#### 7.5.2 LP Allocation Calculation

```
Your Daily LP Allocation = (Your Weighted LP ÷ Global Total Weighted LP) × Daily LP Pool
```

LP allocations are distributed across all authorized gauges from a single global pool. All stakers across all gauges compete for the same daily allocation based on their weighted LP share.

**Example (Phase A - No Lock):**
- Your LP tokens staked: 50,000 LP (1.0x weight = 50,000 effective)
- Global total weighted LP across all gauges: 1,000,000
- Daily LP pool: 5,000 ZARIX
- Your daily allocation: (50,000 ÷ 1,000,000) × 5,000 = **250 ZARIX**

#### 7.5.3 LP Lock Weight System

LP allocation weight is determined by lock duration commitment. Longer lock periods result in higher allocation weight within the fixed daily pool. Lock multipliers range from 1.0x (no lock) to 2.0x (365-day lock).

*See Appendix B.3 for complete LP Lock Multiplier reference table.*

**Weighted Share Calculation Example:**

```
┌─────────────────────────────────────────────────────────────────────────┐
│                         EXAMPLE CALCULATION                              │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  Daily LP Pool: 5,000 ZARIX (FIXED)                                     │
│                                                                          │
│  User A: 50,000 LP × 2.0x (365-day lock) = 100,000 weighted LP          │
│  User B: 50,000 LP × 1.0x (no lock)      =  50,000 weighted LP          │
│  ───────────────────────────────────────────────────────────────────    │
│  Global Total Weighted LP                 = 150,000 weighted LP          │
│                                                                          │
│  User A allocation = (100,000 ÷ 150,000) × 5,000 = 3,333 ZARIX         │
│  User B allocation = ( 50,000 ÷ 150,000) × 5,000 = 1,667 ZARIX         │
│  ───────────────────────────────────────────────────────────────────    │
│  TOTAL DAILY PAYOUT                          = 5,000 ZARIX             │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

**Lock Period Rules:**

| Rule | Description |
|------|-------------|
| **Lock Selection** | Chosen at time of staking |
| **Extension Allowed** | Can extend to longer period anytime |
| **Reduction Not Allowed** | Cannot reduce lock period once set |
| **Early Unstake** | Not permitted during lock period |


#### 7.5.4 LP Gauge Authorization

LP gauges operate on a whitelist-controlled system. A gauge must be authorized before initialization and staking:

| Status | Description | Staking Allowed |
|--------|-------------|-----------------|
| **Authorized** | Gauge is approved for use | Yes |
| **Not Authorized** | Gauge not yet approved | No |
| **Deactivated** | Gauge removed from whitelist | No (existing stakes can unstake) |

**Authorization Process:**
- Governance authorizes/deactivates gauges via `AddLPGauge` / `DeactivateLPGauge` proposals
- Standard governance process applies (60% approval, 25 minimum voters, 48-hour timelock)
- Maximum 10 LP gauges can be active simultaneously

> **Note:** LP gauge operations remain in Standard category as they are bounded, operational changes with limited scope.

#### 7.5.5 Eligible Liquidity Pools

The protocol does not create or control any liquidity pools. Liquidity pools are created voluntarily by community members on supported DEX platforms.

| Aspect | Description |
|--------|-------------|
| **Pool Creation** | Community members create pools on Raydium, Orca, or other Solana DEXs |
| **Gauge Authorization** | Community-created pools can be authorized for LP allocations via governance |
| **Price Discovery** | 100% community-driven; protocol does not set or influence token pricing |
| **Supported Platforms** | Any Solana-compatible DEX (Raydium, Orca, etc.) |

**LP Gauge Authorization Process:**
1. Community member creates a liquidity pool on a supported DEX
2. Governance proposal submitted to authorize LP gauge for the pool
3. Community votes (60% approval, 25 minimum voters required)
4. Upon approval, LP gauge is activated and liquidity providers can receive allocations

### 7.6 Halving Mechanism

Both staker and LP allocations halve simultaneously every 730 days (2 years):

The halving schedule is immutable and triggered by elapsed time from contract deployment. Both allocation streams halve simultaneously to maintain the 75/25 ratio. Minimum daily rate (floor) is 2,500 ZARIX/day.

*See Section 7.3 for complete distribution schedule and Appendix B.4 for halving impact calculations.*

### 7.7 Staking Parameters

| Parameter | Value | Governance Adjustable |
|-----------|-------|----------------------|
| **Minimum Stake** | 10,000 ZARIX | Yes (Range: 1 - 100,000) |
| **Minimum Lock Period** | 1 Year (365 Days) | No |
| **Maximum Lock Period** | 7 Years (2,555 Days) | No |
| **Unlock Cooldown** | None (Instant) | No |
| **Early Unlock** | Not Permitted | — |
| **Partial Unstake** | Available for 3+ year locks after Month 12 | No |
| **Allocation Accrual Cap** | 10 Years after lock expiration | No |

*Changes to minimum stake requirements apply only to new stakes. Existing stakes remain valid under their original terms.*

### 7.8 Lock Duration & Voting Power

Voting power is weighted based on lock duration commitment. Multipliers range from 1.0x (1-year lock) to 4.0x (7-year lock). Voting Power is calculated as: `Staked Amount × Lock Multiplier`.

*See Appendix C for complete voting power calculation examples.*

### 7.9 Partial Unstake System

For stakers with lock periods of 3 years or longer, a partial unstake option is available:

**Mechanism:**
- After completing the first 12 months, stakers can unstake proportional monthly amounts
- Monthly unstake limit = Remaining Stake ÷ Remaining Months
- Remaining staked balance continues receiving proportional allocations
- Voting power adjusts proportionally with remaining stake
- One partial unstake per 30 days maximum

*See Appendix D for detailed partial unstake calculation examples.*

**Restrictions:**
- Lock periods under 3 years: No partial unstake permitted
- Must wait 12 months before first partial unstake
- Maximum one partial unstake per 30 days
- Full unstake available only after complete lock period expiration
- Partial unstakes are optional
- All pending allocations must be claimed before partial unstake (prevents allocation loss)

### 7.10 Principal Protection

ZARIX implements principal protection ensuring that user principal (staked amount) is available for unstake after the lock period, regardless of distribution pool status:

| Scenario | Principal Status | Allocations Status |
|----------|-----------------|----------------|
| **Pool Healthy** | Unstakable | Fully Claimable |
| **Pool at Reserve** | Unstakable | Paused (governance protection) |
| **Pool Exhausted** | Unstakable | Not available |

### 7.11 Epoch-Based Allocation System

ZARIX implements an epoch-based allocation calculation system that ensures fair distribution.

#### 7.11.1 Epoch Parameters

| Parameter | Value |
|-----------|-------|
| **Epoch Duration** | 1 Day (24 hours) |
| **Epoch Calculation** | `(Current Time - Genesis) ÷ Seconds Per Day` |
| **Snapshot Storage** | Last 45 epochs (~1.5 months of historical data) |
| **Max Epochs Per Claim** | 30 epochs (gas optimization) |

An epoch is a fixed time period (1 day) during which the network state is considered constant. At each epoch boundary, the protocol takes a snapshot of `total_network_staked` for accurate historical allocation calculation.

#### 7.11.2 Stake Activation Flow

```
┌─────────────────────────────────────────────────────────────────────────┐
│                      STAKE ACTIVATION TIMELINE                          │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  Epoch N (Current)          Epoch N+1             Epoch N+2             │
│  ════════════════           ═══════════           ═══════════           │
│                                                                          │
│  User stakes at 2PM         Stake becomes         First allocations     │
│  ↓                          "Active"              claimable             │
│  Stake is "PENDING"         ↓                     ↓                     │
│  Not accruing yet           Starts accruing       Can claim             │
│  Not in pool total          Added to pool         epoch N+1 alloc.      │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

**Stake Status Indicators:**

| Status | Description | Receiving Allocations? | Voting Power? |
|--------|-------------|------------------|---------------|
| **PENDING** | Created this epoch, waiting for activation | No | No |
| **ACTIVE** | Activation epoch passed, contributing to pool | Yes | Yes |

**Voting Power Activation:**

Voting power is granted only when a stake becomes active (next epoch after creation). This prevents flash-stake attacks where users could stake, vote, and immediately unstake. Voting power is added to the user's account upon the first allocation claim after stake activation.

#### 7.11.3 Fair Allocation Calculation

The epoch system ensures historical allocation accuracy:

**With Epochs:**
```
Epoch 1-5: Pool = 1M, User A = 10%
           Allocation per epoch: 1,500 ZARIX (LOCKED)

Epoch 6:   User B's stake activates, pool = 1.175M
           User A = 8.51% for NEW epochs only
           
User A claims:
           Epoch 1-5: 5 × 1,500 = 7,500 ZARIX (historical, protected)
           Epoch 6+:  At new rate (1,276/day)
```

#### 7.11.4 Epoch Snapshots

The protocol stores the last 45 epochs (~1.5 months) of `total_network_staked` values:

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    EPOCH SNAPSHOT BUFFER (45 Epochs)                     │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  Index:  [0]    [1]    [2]    [3]  ...  [43]   [44]                     │
│  Value: 1.0M   1.0M   1.0M   1.175M ... 2.5M   2.5M                     │
│                              ↑                                           │
│                        New stake activated                               │
│                                                                          │
│  BATCH PROCESSING: Max 30 epochs per claim transaction                  │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

### 7.12 LP Provider vs Staker Comparison

| Aspect | Stakers | LP Providers |
|--------|---------|--------------|
| **Daily Allocation (Phase A)** | 15,000 ZARIX (75%) | 5,000 ZARIX (25%) |
| **Lock Requirement** | 1-7 year lock required | Optional (0-365 days) |
| **Lock Effect** | Voting power multiplier | Allocation weight (up to 2.0x) |
| **Governance Voting** | Yes (voting power by lock) | No voting power |
| **Risk Profile** | Token lock period | Impermanent loss consideration |
| **Exit Flexibility** | Limited (lock period) | Flexible or locked (user choice) |
| **Halving Impact** | Both streams halve together | Both streams halve together |

### 7.13 Governance Reserve & Pool Management

To ensure governance continuity as the distribution pool depletes, ZARIX implements a multi-tier protection system:

#### 7.13.1 Governance Reserve

| Parameter | Value |
|-----------|-------|
| **Reserve Amount** | 3,750,000 ZARIX (5% of 75M staker allocation from Network Pool) |
| **Purpose** | Maintain voting power availability during pool depletion |

#### 7.13.2 Three-Tier Pool Management

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    POOL STATUS TIERS                                     │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  TIER 1: HEALTHY (Pool > 3,750,000 ZARIX)                               │
│  ════════════════════════════════════════                               │
│  ✅ New stakes permitted                                                │
│  ✅ Full allocation claims                                              │
│  ✅ Governance active                                                   │
│  ✅ Unstaking permitted                                                 │
│                                                                          │
│  TIER 2: GOVERNANCE RESERVE (Pool ≤ 3,750,000 ZARIX)                    │
│  ════════════════════════════════════════════════════                   │
│  ❌ New stakes PAUSED                                                   │
│  ❌ Allocation claims PAUSED (preserves reserve)                        │
│  ✅ GOVERNANCE FULLY ACTIVE (voting power preserved)                    │
│  ✅ Principal unstake permitted                                         │
│                                                                          │
│  TIER 3: EMERGENCY (Pool < 1,000,000 ZARIX)                             │
│  ══════════════════════════════════════════                             │
│  🚨 All allocation claims and new stakes remain paused                   │
│  🚨 Governance remains active for emergency decisions                    │
│  ✅ Principal unstake permitted                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

*See Appendix F.2 for detailed pool status tier table.*

### 7.14 Post-Distribution Phase

When the 100,000,000 token Network Participation Pool is exhausted (~88 years):

- Total supply remains fixed at 150,000,000 ZARIX
- Staking continues to provide governance participation rights
- Stakers maintain voting power for protocol decisions
- Governance reserve ensures voting capability exists for future decisions
- LP allocations cease (pool exhausted)
- Governance utility and voting rights continue unchanged
- Future utility expansions subject to governance approval

---

## 8. Governance Framework

### 8.1 Core Principle

ZARIX governance operates on the principle of community sovereignty. With zero founder token allocation, governance is 100% community-controlled.

### 8.2 Governance Parameters

| Parameter | Value | Purpose |
|-----------|-------|---------|
| **Quorum** | 34% of total staked supply (default, governance adjustable 10%-51%) OR 100,000 VP (whichever is higher) | Minimum participation for valid vote |
| **Approval Threshold** | 60% | Required "Yes" votes for passage |
| **Execution Timelock** | 48 Hours | Review period before implementation |
| **Emergency Timelock** | 0 Hours (Pause) / 24 Hours (Unpause) | Asymmetric: immediate emergency stop, delayed resumption |
| **Supermajority Threshold** | 80% | Required for critical changes |
| **Min Voters (Standard)** | 25 unique wallets | Anti-whale protection for 60% proposals |
| **Min Voters (Supermajority)** | 100 unique wallets | Anti-whale protection for 80% proposals |
| **Min Voters (Upgrade)** | 150 unique wallets | Anti-whale protection for 85% upgrade proposals |
| **Min Voting Power to Propose** | 500,000 Voting Power (default) | Prevents spam proposals |
| **Min Network Staked for Execution** | 500,000 ZARIX | Ensures sufficient network participation before governance changes take effect |

*Quorum is calculated as a percentage of total_network_staked (total tokens actively staked). The quorum percentage is governance-adjustable between 10% and 51%, with a default of 34%.*

#### 8.2.1 Multi-Track Governance System

ZARIX implements a multi-track governance system with three proposal categories that can run in parallel, based on international DAO standards (Uniswap, Compound, Aave, MakerDAO):

| Category | Approval Required | Min Voters | Use Cases |
|----------|-------------------|------------|-----------|
| **Standard** | 60% | 25 wallets | Low-risk operations: min stake, claim period, LP gauges, ecosystem dev cap |
| **Critical** | 80% | 100 wallets | High-risk controls: timelock, quorum, pause, governance access, economics, treasury, partnerships |
| **Upgrade** | 85% | 150 wallets | Program upgrades (buffer + code hash verified on-chain) |

**System Characteristics:**
- Different proposal types don't block each other
- One proposal per category at a time
- Allows parallel governance for unrelated topics
- Critical changes require broader community consensus (80% supermajority)
- Upgrade changes require highest threshold (85% supermajority)
- Emergency controls (pause), governance rules (quorum, timelock), and access control (min voting power) all require Critical category

#### 8.2.2 Proposal Creation Requirements

| Parameter | Default | Governance Range | Description |
|-----------|---------|------------------|-------------|
| **Min Voting Power to Propose** | 500,000 VP | 100,000 - 1,000,000 VP | Minimum voting power required to create a proposal |

**ZARIX Required for 500K Voting Power:**

| Lock Period | Multiplier | ZARIX Required |
|-------------|------------|----------------|
| 1 Year | 1.0x | 500,000 ZARIX |
| 2 Years | 1.5x | 333,333 ZARIX |
| 3 Years | 2.0x | 250,000 ZARIX |
| 4 Years | 2.5x | 200,000 ZARIX |
| 5 Years | 3.0x | 166,667 ZARIX |
| 7 Years | 4.0x | 125,000 ZARIX |

#### 8.2.3 Anti-Whale Protection

To prevent large token holders from dominating governance decisions, ZARIX implements minimum unique voter requirements:

| Proposal Type | Approval Required | Min Unique Voters | Purpose |
|--------------|-------------------|-------------------|---------|
| **Standard** | 60% | 25 wallets | Prevents small groups from passing routine changes |
| **Supermajority** | 80% | 100 wallets | Critical changes require broad community consensus |
| **Upgrade** | 85% | 150 wallets | Program upgrades require broadest community consensus |

### 8.3 Voting Eligibility

To participate in governance:

1. Tokens staked with active lock period
2. Voting power = Staked Amount × Lock Multiplier
3. One vote per proposal per wallet
4. Votes recorded on-chain and publicly verifiable

### 8.4 Governance Scope

**STANDARD Category (60% Approval, 25 Min Voters):**

Low-risk operational parameters with limited scope and bounded values.

| Change Type | Description |
|-------------|-------------|
| **UpdateMinStakeAmount** | Adjust minimum stake (1 - 100,000 ZARIX) |
| **UpdateClaimPeriod** | Adjust claim period (1 - 30 days) |
| **AddLPGauge** | Add new LP gauge for a pool |
| **DeactivateLPGauge** | Deactivate an existing LP gauge |
| **AdjustEcosystemDevCap** | Adjust monthly ecosystem development fund cap (0 - 100,000 ZARIX) |

**CRITICAL Category (80% Supermajority, 100 Min Voters):**

High-risk governance controls, economics, and emergency powers based on international DAO standards (Uniswap, Compound, Aave, MakerDAO).

| Change Type | Description | Risk Rationale |
|-------------|-------------|----------------|
| **UpdateTimelock** | Adjust execution timelock (24 hours - 7 days) | Security window change - lower timelock enables faster attack execution |
| **UpdateQuorum** | Adjust quorum percentage (10% - 51%, default 34%) | Self-referential governance rule change |
| **SetPause** | Pause/unpause protocol | Emergency freeze capability — pause executes immediately after vote, unpause requires 24-hour timelock |
| **UpdateMinVotingPowerToPropose** | Adjust proposal threshold (100K - 1M VP) | Governance access control - can exclude/include voters |
| **UpdateAllocationRatio** | Adjust staker/LP ratio (50-75% for stakers) | Direct financial impact on all participants |
| **UpdateVotingMultipliers** | Adjust voting power multipliers (1.0x - 10.0x) | Voting power economics change |
| **UpdateLPMultipliers** | Adjust LP lock multipliers (1.0x - 5.0x) | LP reward economics change |
| **PauseEcosystemDev** | Pause/unpause ecosystem development fund claims | Treasury control - emergency power |
| **UpdateDeveloperAddress** | Change the developer address for ecosystem fund claims | Authority change - fund recipient control |
| **ApprovePartnership** | Mint tokens for partnerships/exchanges with optional lock period | Treasury fund release |

> **Note:** TransferDeployer and RevokeDeployer have been **REMOVED**. The deployer field in protocol state is just an identity marker with **ZERO functionality**. Deployer has NO powers after launch - the protocol is 100% community-controlled from day one.

### 8.5 Governance Limitations

The following are outside governance scope and cannot be modified:

| Parameter | Status |
|-----------|--------|
| **Total Token Supply** | Immutably fixed at 150,000,000 |
| **Freeze Authority** | Permanently renounced |
| **Halving Schedule** | Immutably programmed |
| **Minimum Lock Period** | Fixed at 1 Year (365 Days) |
| **Maximum Lock Period** | Fixed at 7 Years (2,555 Days) |
| **Distribution Pool Balances** | Immutably allocated at initialization |

### 8.6 Proposal Lifecycle

```
┌─────────────┐    ┌─────────────┐    ┌──────────────────┐    ┌─────────────┐
│  Draft      │───►│  Active     │───►│  Succeeded       │───►│  Executed   │
│  Proposal   │    │  Voting     │    │  (Challenge       │    │             │
└─────────────┘    └──────┬──────┘    │   Window /        │    └─────────────┘
                          │           │   Timelock)       │
                          │           └────────┬─────────┘
                          │                    │
                          ▼                    ▼
                   ┌─────────────┐    ┌──────────────────┐
                   │  Defeated   │    │  Vetoed          │
                   │  (Failed)   │    │  (Community      │
                   └─────────────┘    │   Override)      │
                          │           └──────────────────┘
                          ▼                                      
                   ┌─────────────┐                               
                   │  Expired    │                               
                   │  (14 Days)  │                               
                   └─────────────┘                               
```

**Proposal States:**

| State | Description |
|-------|-------------|
| **Draft** | Proposal submitted via `ProposeChange` instruction |
| **Active Voting** | Community voting in progress (YES/NO votes accepted) |
| **Succeeded (Challenge Window)** | Approval threshold met, timelock started — community can still vote NO to veto |
| **Vetoed** | Community override — enough NO votes accumulated during challenge window to defeat the proposal |
| **Defeated** | Approval threshold not met during voting period |
| **Expired** | 14-day limit reached without execution |
| **Executed** | Timelock passed, proposal changes applied on-chain |

#### 8.6.1 Proposal Expiry Mechanism

To prevent proposals from getting permanently stuck (e.g., if the proposer loses their wallet), ZARIX implements a 14-day expiry mechanism:

| Parameter | Value |
|-----------|-------|
| **Expiry Period** | 14 Days from proposal creation |
| **Who Can Cancel** | Proposer (always), or any user with sufficient voting power (after expiry) |
| **Auto-Cleanup** | Expired proposals are automatically cleaned up if an execute attempt is made |

**Expiry Rules:**
- After 14 days, any user with minimum voting power to propose can cancel the expired proposal, **regardless of quorum status**
- The proposer can cancel their own non-expired proposal (unless quorum has been reached)
- The proposer can always cancel their own expired proposal, even if quorum was reached
- If an execute attempt is made on an expired proposal, the proposal slot is automatically cleaned up
- This prevents governance from being permanently blocked by abandoned or stuck proposals

#### 8.6.2 Community Veto (Challenge Window)

The timelock period (see Section 8.2) doubles as a **Challenge Window**. During this period, community members can continue casting NO votes via the standard `RejectProposal` instruction. If accumulated NO votes exceed the category's rejection threshold, the proposal is automatically defeated and its slot is cleared for new submissions.

**Rejection Threshold:**
A proposal is vetoed when NO votes make it mathematically impossible to maintain the required approval ratio. The rejection threshold is derived from the category's approval threshold (see Section 8.2.1):

| Category | Rejection Threshold |
|----------|-------------------|
| **Standard** | NO votes > 40% of total voted (cannot maintain 60% approval) |
| **Critical** | NO votes > 20% of total voted (cannot maintain 80% approval) |
| **Upgrade** | NO votes > 15% of total voted (cannot maintain 85% approval) |

Early rejection activates only after at least half the category's minimum voter count has participated, preventing premature veto by a small group.

**On Veto:**
- Proposal marked inactive, data cleared, slot freed immediately
- Execution becomes impossible
- No admin, guardian, or multisig involvement — purely on-chain math

**Example (Standard Proposal):**

| Step | Votes For | Votes Against | Total Voted | Approval % | Result |
|------|-----------|---------------|-------------|-----------|--------|
| Initial approval | 6,400 VP | 0 VP | 6,400 VP | 100% | Timelock starts |
| During challenge window | 6,400 VP | 200 VP | 6,600 VP | 97% | Approved |
| More NO votes arrive | 6,400 VP | 12,200 VP | 18,600 VP | 34% | **Vetoed** |

### 8.7 Community-Controlled Parameters

The following parameters are controlled by community governance with 80% supermajority requirement:

#### 8.7.1 Daily Allocation Ratio

The total daily allocation is fixed at 20,000 ZARIX/day (subject to halving). Governance can only adjust the distribution ratio between stakers and LPs:

| Parameter | Default Value | Governance Range | Description |
|-----------|---------------|------------------|-------------|
| **Total Daily Allocation** | 20,000 ZARIX | Fixed (Immutable) | Cannot be changed by governance |
| **Staker Percentage** | 75% | 50% - 75% | Stakers' share of total daily allocation |
| **LP Percentage** | 25% | 25% - 50% | LPs' share (100% - Staker %) |

**Example at Different Ratios:**

| Ratio | Staker Daily | LP Daily | Total |
|-------|--------------|----------|-------|
| 75/25 (default) | 15,000 ZARIX | 5,000 ZARIX | 20,000 |
| 60/40 | 12,000 ZARIX | 8,000 ZARIX | 20,000 |
| 50/50 | 10,000 ZARIX | 10,000 ZARIX | 20,000 |

#### 8.7.2 Protocol Parameters

| Parameter | Default Value | Governance Range | Description |
|-----------|---------------|------------------|-------------|
| **Minimum Stake Amount** | 10,000 ZARIX | 1 - 100,000 ZARIX | Minimum tokens required to stake |
| **Claim Period** | 1 Day | 1 - 30 Days | Minimum time between allocation claims |
| **Execution Timelock** | 48 Hours | 24 Hours - 7 Days | Delay before approved proposals execute |
| **Quorum Percentage** | 34% | 10% - 51% | Minimum % of staked tokens required to vote for proposal validity |

#### 8.7.3 Voting Power Multipliers

Voting power multipliers range from 1.0x (1-year lock) to 4.0x (7-year lock) by default. Governance can adjust these within the range of 1.0x - 10.0x per lock tier. Multipliers must be non-decreasing (longer lock = more power).

*See Appendix C for default voting power multiplier values.*

#### 8.7.4 LP Lock Multipliers

LP lock multipliers range from 1.0x (no lock) to 2.0x (365-day lock) by default. Governance can adjust these within the range of 1.0x - 5.0x per lock tier. Multipliers must be non-decreasing (longer lock = higher weight).

*See Appendix B.3 for default LP lock multiplier values.*

#### 8.7.5 Validation Rules

| Rule | Description |
|------|-------------|
| **Bounds Checking** | Values must be within allowed ranges |
| **Non-Decreasing** | Multipliers must increase with lock duration |
| **Supermajority** | 80% approval required for all parameter changes |
| **Min Voters** | 100 unique wallets for supermajority, 150 for upgrade proposals |

#### 8.7.6 Immutable Parameters

The following parameters are permanently fixed and cannot be changed by governance:

| Parameter | Value | Rationale |
|-----------|-------|-----------|
| **Total Daily Allocation** | 20,000 ZARIX/day | Tokenomics integrity |
| **Halving Schedule** | 730 days (2 years) | Economic predictability |
| **Minimum Lock Period** | 1 Year (365 Days) | Core protocol design |
| **Maximum Lock Period** | 7 Years (2,555 Days) | Prevents excessive lock commitments |
| **Partial Unstake Eligibility** | 3+ year locks, after Month 12 | Fairness mechanism |
| **Allocation Accrual Cap** | 10 years after lock expiration | Sustainability protection |
| **Epoch Duration** | 24 hours (1 day) | Technical stability |
| **Epoch Snapshot Count** | 45 epochs (~1.5 months) | Historical allocation accuracy |
| **Max Epochs Per Claim** | 30 epochs | Gas optimization |
| **Total Supply** | 150,000,000 ZARIX | Immutable by design |
| **Staker Percentage Bounds** | 50% - 75% | Ensures balanced distribution |

---

## 9. On-Chain Treasury Management

### 9.1 Vault Architecture

All protocol funds are secured in Program Derived Address (PDA) vaults:

| Vault | Purpose | Access Control |
|-------|---------|----------------|
| Staker Allocation Pool | Staking allocation distribution (75%) | Staking Program Only |
| LP Allocation Pool | LP gauge allocation distribution (25%) | LP Gauge Program Only |
| Treasury PDA | Ecosystem Development Fund + Partnership Budget (20M unminted) | Mint-on-demand via governance/auto-claim |

*Note: Protocol does not hold or control any liquidity. Liquidity is provided by community members on DEXs.*

### 9.2 Security Guarantees

| Guarantee | Description |
|-----------|-------------|
| **No Manual Signing** | No individual holds private keys to vault addresses |
| **Programmatic Access** | Funds move exclusively via smart contract execution |
| **Governance Override** | Critical actions require community approval |
| **Full Transparency** | All transactions publicly verifiable on-chain |
| **Audit Trail** | Complete history of fund movements permanently recorded |
| **Replay Protection** | Each treasury change uses a unique nonce preventing double-execution |

### 9.3 Treasury Change Protection

Treasury changes implement replay protection to prevent the same governance-approved change from being applied multiple times:

| Protection | Description |
|------------|-------------|
| **Proposal Nonce** | Each executed proposal has a unique identifier (timestamp) |
| **Single Application** | Once a treasury change is applied, the proposal is cleared |
| **Nonce Tracking** | Protocol tracks last applied nonce per proposal category |
| **Rejection on Replay** | Attempting to apply the same proposal twice results in error |

---

## 10. Smart Contract Architecture

### 10.1 Authority Status

| Authority | Status | Implication |
|-----------|--------|-------------|
| **Mint Authority** | Treasury Program PDA | Controlled minting for treasury allocations only |
| **Freeze Authority** | Permanently Renounced | No account can be frozen |
| **Upgrade Authority** | Deployer (Launch Phase) → Community Governance (Post-Maturity) | See Section 10.1.1 |
| **Emergency Pause** | Governance Only | All pause/unpause requires community vote |
| **Parameter Changes** | Governance Only | All changes require community vote |
| **Proposal Cancel** | Proposer or Community Only | No individual override privileges |

#### 10.1.1 Upgrade Authority Transition

During the initial launch period, the program upgrade authority is retained by the deployer to enable rapid response to critical security vulnerabilities. This approach is standard practice for newly launched blockchain protocols and ensures protocol stability.

**Launch Phase:**
- Upgrade authority retained for security patches and critical bug fixes
- All protocol parameter changes still require community governance approval
- No special privileges within protocol operations

**Post-Maturity Transition:**
Upon protocol maturity (target: within 90 days of mainnet launch or earlier if no critical issues arise):
1. Upgrade authority transferred to community governance
2. All future program upgrades require community vote
3. Transfer announcement made through official channels
4. Transaction hash of authority transfer publicly published

### 10.2 Governance Model

All protocol parameter modifications require community approval:

| Principle | Description |
|-----------|-------------|
| **Community Sovereignty** | All changes require governance proposal, community vote, and timelock execution |
| **Transparent Operations** | Every protocol modification is publicly proposed, voted upon, and executed on-chain |
| **Permissionless Operations** | Anyone can initialize LP gauges, treasury (after governance approval) |
| **No Override Privileges** | Only proposer can cancel their own proposal, or community after 14-day expiry |

**Governance-Required Operations:**

All protocol changes must follow the governance process:

1. Submit proposal via `ProposeChange` instruction
2. Community voting period (quorum + approval threshold required)
3. Timelock execution delay (48 hours standard)
4. On-chain execution via `ExecuteProposal` (requires minimum 500,000 ZARIX total network staked)

### 10.3 Program Upgrade Process

**Launch Phase:** Program upgrades performed by deployer for rapid security response.

**Post-Maturity:** Program upgrades controlled by community governance:

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    PROGRAM UPGRADE WORKFLOW                              │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  Developer writes new code                                               │
│          ↓                                                               │
│  Build program: cargo build-sbf                                          │
│          ↓                                                               │
│  Create buffer: solana program write-buffer ./target/deploy/zarix.so    │
│          ↓                                                               │
│  Transfer buffer authority to Governance PDA                             │
│          ↓                                                               │
│  Create upgrade proposal on ZARIX Governance UI                          │
│          ↓                                                               │
│  Community votes (85% supermajority required, 150 minimum voters)        │
│          ↓                                                               │
│  Wait for timelock period (7 days)                                       │
│          ↓                                                               │
│  Execute proposal → Program upgraded!                                    │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

**Governance UI:** ZARIX provides a built-in governance interface at `/governance/upgrades`.

#### 10.3.1 Code Hash Verification

Every program upgrade is cryptographically verified on-chain. The proposal includes both the buffer address and a SHA-256 code hash of the compiled binary. At execution time, the on-chain program validates that the submitted buffer and code hash match exactly what the community approved — ensuring no code can be altered between vote and deployment.

```
UPGRADE VERIFICATION FLOW:
  Developer publishes source code → Community reviews on GitHub
  → Developer builds binary & computes SHA-256 hash
  → UpgradeProgram proposal submitted (buffer + code_hash)
  → Community votes (85% supermajority, 150 voters, quorum)
  → Timelock period → On-chain verification → Program upgraded
```

**Security Properties:**
- **Trustless verification:** The on-chain program enforces that the deployed code matches the community-approved hash
- **No individual upgrade authority:** No wallet — including the original deployer — holds upgrade power; only the governance PDA can authorize upgrades
- **Full transparency:** Source code is publicly available for review before any vote
- **Immutable approval:** Once a proposal passes, the buffer and hash are locked — no substitution is possible

### 10.4 Emergency Pause (Governance Only)

ZARIX implements community-controlled emergency procedures with an asymmetric timelock design:

```
ZARIX PROTOCOL EMERGENCY FLOW:
  Pause:   Issue detected → Submit SetPause proposal → Community votes (80%) → Immediate execution
  Unpause: Submit SetPause proposal → Community votes (80%) → 24-hour timelock → Protocol resumes
```

**Design Rationale:**
- **Immediate Pause:** When the protocol is under attack, every second counts. Requiring a timelock before pausing would leave the protocol exposed during an active exploit. Pause executes immediately upon governance approval (0-second timelock).
- **Delayed Unpause:** To prevent premature resumption before a vulnerability is fully resolved, unpausing requires a 24-hour timelock after governance approval. This ensures the community has time to verify that the underlying issue has been addressed.
- **Community Consent:** Both pause and unpause require 80% supermajority with 100 minimum unique voters (Critical category).

**How Emergency Situations Are Handled:**
1. Anyone with sufficient voting power submits a `SetPause { paused: true }` governance proposal
2. Community votes under Critical category (80% supermajority, 100 minimum voters)
3. Upon approval, protocol pauses immediately (no timelock)
4. To unpause: separate `SetPause { paused: false }` proposal → vote → 24-hour timelock → execution

### 10.5 Key Governance Parameters

| Parameter | Value | Description |
|-----------|-------|-------------|
| **Standard Approval** | 60% | For low-risk operations: min stake, claim period, LP gauges, ecosystem dev cap |
| **Critical Approval** | 80% | For high-risk controls: timelock, quorum, pause, governance access, economics, treasury |
| **Standard Min Voters** | 25 | Anti-whale protection |
| **Critical Min Voters** | 100 | Broader consensus required |
| **Upgrade Min Voters** | 150 | Broadest consensus for program upgrades |
| **Timelock** | 48 hours (standard) / 0 hours (pause) / 24 hours (unpause) | Review period before execution (asymmetric for emergency operations) |
| **Min Network Staked** | 500,000 ZARIX | Execution gate — proposals can't execute below this threshold |

### 10.6 Security Audits

Prior to launch, all smart contracts undergo:

| Audit Component | Description |
|-----------------|-------------|
| **Third-Party Audit** | Professional security audit by recognized firm |
| **Test Suite** | Comprehensive test suite verification |
| **Formal Verification** | Critical functions formally verified |
| **Bug Bounty** | Program established for ongoing security |
| **Monitoring** | Continuous security monitoring post-deployment |

---

## 11. Token Utility

### 11.1 Native Protocol Utility

ZARIX provides utility through its core protocol features:

| Utility | Description |
|---------|-------------|
| **Governance Participation** | Stake ZARIX to participate in protocol governance and vote on proposals |
| **Staking Allocations** | Receive network participation allocations from the fixed 100M distribution pool |
| **Liquidity Provision** | Provide liquidity to receive LP allocations and support ecosystem trading |
| **Voting Power** | Lock periods determine governance influence (1-7 year locks = 1x-4x multiplier) |

### 11.2 Governance Rights

ZARIX stakers gain the right to:

- Vote on protocol parameter changes
- Approve or reject smart contract upgrades
- Control Partnership Budget allocations
- Participate in emergency response decisions
- Shape the future direction of the protocol

### 11.3 Third-Party Integrations

The protocol may explore partnerships with third-party service providers. Any such integrations will be announced through official channels.

---

## 12. Future Development

The following utilities are under consideration for future implementation through governance:

| Utility | Description | Status |
|---------|-------------|--------|
| **Fee Adjustments** | Modified platform fee structures for token users | Under Consideration |
| **Premium Features** | Additional tools accessible to active ecosystem participants | Under Consideration |
| **Governance Gating** | Minimum voting power requirements for proposal creation | Implemented |
| **ZARIX DEX** | Native decentralized exchange integration | Under Consideration |

### 12.1 Development Framework

Future utilities are developed through:

- Technical feasibility assessment
- Governance approval by token holder community
- Compliance review as appropriate

**Protocol Design Principles:**
- Focus on utility access and governance participation
- Token distribution follows fixed allocation schedule
- Future developments subject to governance approval
- All utilities designed for consumption within ecosystem

---

## 13. Technical Appendices

### Appendix A: Token Distribution Timeline

| Milestone | Allocation | Cumulative | Notes |
|-----------|-----------------|----------------------|-------|
| Launch (90-day window) | Up to 30,000,000 | Up to 30,000,000 | 30M Community Airdrop (on-demand mint) |
| Month 1 | +83,333 (EDF vesting) | ~30,083,333 | Ecosystem Development Fund vesting begins |
| Year 1 | +1,000,000 (EDF) | ~31,000,000 | Ongoing ecosystem dev |
| Year 5 | +1,000,000/year (EDF) | ~35,000,000 | Mid-term milestone |
| Year 10 | Ecosystem Dev complete | ~40,000,000 | EDF exhausted |
| Year 10+ | Staking + LP allocations only | Variable | Network participation continues until pool exhausted |

*Note: Unclaimed airdrop tokens are never minted, effectively reducing total supply. Network Participation Pool distributions (100M) are separate and add to supply based on staker/LP claims over ~88 years.*

### Appendix B: Allocation Calculations

#### B.1 Staker Allocation Calculation

Daily allocation per staker = (Your Staked Amount ÷ Total Staked Amount) × Daily Staker Allocation

**Example (Phase A):**
- Your stake: 100,000 ZARIX
- Total staked: 10,000,000 ZARIX
- Daily staker allocation: 15,000 ZARIX
- Your daily allocation: (100,000 ÷ 10,000,000) × 15,000 = **150 ZARIX**

#### B.2 LP Provider Allocation Calculation (Weighted Share Model)

**Formula:**
```
Your Effective LP = Your LP Tokens × Your Multiplier
Total Effective LP = Sum of (Each User's LP × Their Multiplier)
Your Daily Allocation = (Your Effective LP ÷ Total Effective LP) × Daily LP Allocation
```

**Example (Phase A - Mixed Lock Periods):**

| User | LP Staked | Multiplier | Effective LP |
|------|-----------|------------|--------------|
| User A | 50,000 LP | 2.0x (365 days) | 100,000 |
| User B | 50,000 LP | 1.0x (no lock) | 50,000 |
| **Total** | 100,000 LP | - | **150,000** |

Daily LP Allocation: 5,000 ZARIX (FIXED)

| User | Calculation | Daily Allocation |
|------|-------------|--------------|
| User A | (100,000 ÷ 150,000) × 5,000 | **3,333 ZARIX** |
| User B | (50,000 ÷ 150,000) × 5,000 | **1,667 ZARIX** |
| **Total Payout** | - | **5,000 ZARIX** |

#### B.3 LP Lock Multiplier Reference

| Lock Period | Multiplier | Weight Increase |
|-------------|------------|-----------------|
| No Lock | 1.00x | Base weight |
| 7 Days | 1.05x | +5% weight |
| 30 Days | 1.15x | +15% weight |
| 90 Days | 1.50x | +50% weight |
| 180 Days | 1.75x | +75% weight |
| 365 Days | 2.00x | +100% weight |

#### B.4 Halving Impact on Allocations

| Phase | Year | Staker Daily | LP Daily | Total Daily |
|-------|------|--------------|----------|-------------|
| A | 0-2 | 15,000 | 5,000 | 20,000 |
| B | 2-4 | 7,500 | 2,500 | 10,000 |
| C | 4-6 | 3,750 | 1,250 | 5,000 |
| D | 6-8 | 1,875 | 625 | 2,500 |
| E+ | 8+ | 1,875 | 625 | 2,500 |

### Appendix C: Voting Power Calculation

Voting Power = Staked Amount × Lock Multiplier

**Example:**
- Staked: 50,000 ZARIX
- Lock period: 5 years (3.0x multiplier)
- Voting power: 50,000 × 3.0 = **150,000 VP**

### Appendix D: Partial Unstake Calculation

**Formula:**
```
Monthly Unstake Limit = Remaining Stake ÷ Remaining Months
```

**Example (3-Year Lock):**
- Original stake: 10,000 ZARIX
- Lock period: 36 months
- First partial unstake available: Month 12
- Remaining months at Month 12: 36 - 12 = 24
- Month 12 limit: 10,000 ÷ 24 = **416.67 ZARIX**
- Month 13 limit: 9,583.33 ÷ 23 = **416.67 ZARIX**
- Continues until Month 36 (full unstake complete)

### Appendix E: Ecosystem Development Fund Vesting Calculation

**Ecosystem Development Fund Monthly Release:**
```
Monthly Release = Total Ecosystem Development Fund ÷ 120 months
```

**Calculation:**
- Total fund: 10,000,000 ZARIX
- Duration: 120 months (10 years)
- Monthly release: 10,000,000 ÷ 120 = **~83,333 ZARIX/month**

**Annual Ecosystem Development Budget:**
- Year 1-10: ~1,000,000 ZARIX per year
- Total over 10 years: 10,000,000 ZARIX

### Appendix F: Protection Mechanisms

#### F.1 10-Year Allocation Accrual Cap

**How It Works:**

- Maximum allocation cutoff is calculated as: Lock End Date + 10 Years
- If current time exceeds the cutoff, allocations stop accruing
- Claimable allocations are calculated based on days elapsed since last claim multiplied by daily allocation rate

#### F.2 Governance Reserve Calculation

**Reserve Amount:**

- Initial Staker Pool: 75,000,000 ZARIX (75% of 100M Network Pool)
- Governance Reserve: 5% of Staker Pool = 3,750,000 ZARIX

**Pool Status Tiers:**

| Pool Balance | Status | New Stakes | Claims | Governance | Principal Unstake |
|--------------|--------|------------|--------|------------|-------------------|
| > 3,750,000 ZARIX | Tier 1: Healthy | ✅ Permitted | ✅ Permitted | ✅ Active | ✅ Permitted |
| 1M - 3.75M ZARIX | Tier 2: Reserve Mode | ❌ Paused | ❌ Paused | ✅ Active | ✅ Permitted |
| < 1,000,000 ZARIX | Tier 3: Emergency | ❌ Paused | ❌ Paused | ✅ Active | ✅ Permitted |

#### F.3 Principal Protection Enforcement

**Unstake Rules:**

- Users can unstake their principal only after the lock period has completed
- Pool balance does NOT affect principal unstake availability
- Principal is always accessible after lock expiry, regardless of pool status
- Only allocation claims are subject to pool availability

---

## 14. Definitions

| Term | Definition |
|------|------------|
| **Allocation Rate** | Variable distribution rate based on total stake participation; not a guaranteed return and subject to halving schedule |
| **Community Airdrop** | Backend-verified token distribution (30M ZARIX) via Ed25519 signed authorization and on-demand minting; unclaimed tokens never minted |
| **Community-Led Liquidity** | Liquidity provided by token holders on DEXs, not by protocol |
| **Community Genesis Phase** | Initial protocol phase where all market infrastructure is created organically by community members |
| **Community-Created Markets** | Trading pools and markets established voluntarily by token holders, not by the protocol |
| **Price Discovery** | Process by which token price is determined solely through community market activity |
| **DEX** | Decentralized Exchange |
| **LP** | Liquidity Provider / Liquidity Pool |
| **LP Token** | Receipt token representing share of a liquidity pool |
| **LP Gauge** | Smart contract that tracks LP token deposits and distributes allocations |
| **LP Lock Bonus** | Allocation multiplier (upto 2.0x) based on LP lock duration (0-365 days) |
| **Impermanent Loss** | Value change when providing liquidity due to price divergence |
| **PDA** | Program Derived Address (keyless Solana account) |
| **SPL** | Solana Program Library (token standard) |
| **Community Governance** | Decentralized decision-making framework where token stakers vote on protocol changes |
| **TVL** | Total Value Locked |
| **Halving** | 50% reduction in daily allocation distribution occurring every 2 years |
| **Community-First** | Token model with zero founder allocations |
| **Fixed Supply** | Total token supply permanently capped |
| **Governance Execution** | Automatic on-chain execution of approved proposals |
| **Network Participation Pool** | Reserved tokens distributed as staking and LP allocations |
| **Lock Period** | Mandatory duration tokens must remain staked |
| **Voting Power** | Governance weight calculated from staked amount and lock duration |
| **Partial Unstake** | Optional monthly unstakes for 3+ year locks after Month 12 |
| **Cooldown** | Waiting period between unstake request and token availability |
| **Utility Token** | Digital asset designed for consumption within a specific ecosystem |
| **Governance Reserve** | 5% of staker pool (3,750,000 ZARIX) reserved to maintain voting power during pool depletion |
| **Principal Protection** | Mechanism ensuring staked tokens are unstakable after lock period regardless of pool status |
| **Allocation Accrual Cap** | 10-year maximum period for allocation accumulation after lock period ends |
| **Pool Depletion** | State when distribution pool approaches governance reserve threshold |
| **Supermajority** | 80% approval threshold required for critical governance changes (requires 100 unique voters) |
| **Min Voters** | Anti-whale protection requiring minimum unique wallets (25 for standard, 100 for supermajority, 150 for upgrade) |
| **Community-Controlled Parameters** | Protocol settings adjustable via governance vote (ratio, multipliers, min stake) |
| **Epoch** | 24-hour time period used for fair allocation calculation and stake activation |
| **Epoch Snapshot** | Historical record of total_network_staked at each epoch boundary |
| **Pending Stake** | Newly created stake waiting for next epoch to activate and start accruing allocations |
| **Total Network Staked** | Sum of all active stakes in the protocol, used for quorum calculation |
| **Three-Tier System** | Pool management framework: Healthy (>5%), Reserve Mode (≤5%), Emergency (<1M ZARIX) |
| **Multi-Track Governance** | System allowing parallel proposals in different categories (Standard, Critical) |
| **Governance Gating** | Minimum voting power requirement to create proposals (500K VP default) |
| **Upgrade Authority** | Controls program upgrades; retained by deployer during launch phase, transfers to community governance upon protocol maturity |
| **Batch Processing** | Gas optimization limiting claim to 30 epochs per transaction |
| **Staker Percentage** | Adjustable ratio (50-75%) determining stakers' share of fixed daily allocation |
| **Trustless Governance** | Protocol design where all parameter changes require community governance approval with no admin bypass |
| **Program Upgrade Authority** | Solana BPF Loader authority that controls the ability to deploy new versions of the smart contract; controlled by SPL Governance |
| **LP Gauge Authorization** | Whitelist system controlling which LP pools can receive allocations |
| **Replay Protection** | Nonce-based system preventing double-execution of treasury changes |
| **Proposal Expiry** | 14-day mechanism allowing cancellation of proposals that haven't achieved quorum |
| **Quorum Percentage** | Governance-adjustable threshold (10%-51%, default 34%) for minimum voting participation |

---

## 15. Disclaimers

### 15.1 Token Classification

ZARIX is structured as a utility token providing functional access to ecosystem services:

| Characteristic | Description |
|----------------|-------------|
| **Governance Utility** | Tokens locked for governance participation and network allocations |
| **Decentralized Governance** | Protocol decisions made by community stakeholders through on-chain voting |
| **Fixed Supply Economics** | Total supply permanently capped with no inflationary mechanisms |
| **Transparent Operations** | All allocations, distributions, and fund movements verifiable on-chain |

### 15.2 Securities Disclaimer

**ZARIX tokens are NOT securities and are NOT intended as investment vehicles:**

| Disclaimer | Description |
|------------|-------------|
| **Not an Investment** | ZARIX tokens provide utility access, not profit participation |
| **No Dividends** | No dividend or profit-sharing mechanisms exist |
| **No Guaranteed Returns** | Token value is not guaranteed to appreciate |
| **Service Compensation** | Allocations are compensation for network participation, not investment returns |
| **Not a Prospectus** | This whitepaper is NOT an investment prospectus or offering document |
| **Utility Purpose** | Tokens are designed for consumption within the ZARIX ecosystem |

**Regulatory Compliance:**
- ZARIX is designed as a utility token under applicable regulations
- Token distribution does not constitute a securities offering
- Community Airdrop tokens are distributed without monetary consideration

### 15.3 Market and Price Disclaimer

**The protocol does not create, control, or influence any markets or pricing:**

| Disclaimer | Description |
|------------|-------------|
| **No Protocol Markets** | The protocol does not create, operate, or control any liquidity pools or trading markets |
| **Community-Created Markets** | All trading markets are created voluntarily by independent community members |
| **No Price Setting** | The protocol does not set, suggest, recommend, or influence token pricing |
| **No Price Guarantees** | No representation is made regarding current or future token value |
| **Third-Party Platforms** | All trading occurs on third-party decentralized exchanges not operated by the protocol |
| **Impermanent Loss Risk** | Liquidity providers assume all risks associated with providing liquidity, including impermanent loss |

**Market Creation Disclaimer:**
- Protocol initialization does not constitute market creation or token listing
- The existence of LP gauge infrastructure does not imply the existence of liquidity pools
- Community members who create liquidity pools do so at their own discretion and risk
- The protocol is agnostic to token price and market dynamics

### 15.4 Participation Structure

Token holders are independent participants in a decentralized protocol. The relationship between token holders and protocol operations is defined by protocol mechanics and governance participation.

### 15.5 Risk Acknowledgment

Participants acknowledge:

- Staking allocations are distributed from a fixed, pre-allocated pool and are not guaranteed
- Allocation rates are variable based on total participation and subject to the halving schedule
- Staked principal is available for unstake after the lock period expires
- Pool depletion may affect allocation availability
- Cryptocurrency participation carries inherent risks

### 15.6 Dispute Resolution

Disputes are addressed through:

1. **Informal Resolution:** Good-faith negotiation between parties
2. **Mediation:** If required, through a mutually agreed mediator
3. **Formal Resolution:** Binding arbitration conducted in English

### 15.7 Contact & Resources

| Resource | Link |
|----------|------|
| Website | https://zarix.com |
| Documentation | Coming Soon |
| GitHub | https://github.com/zarix-protocol/zarix |
| Twitter/X | https://x.com/ZarixProtocol |
| Discord | https://discord.gg/zarixprotocol |
| Token Contract | Published upon launch |

### 15.8 Corporate Registration Notice

The protocol development entity is registered and active in the Republic of Panama based on official registry records.

| Field | Value |
|-------|-------|
| Legal Entity Name | ZARIX PROTOCOL INC. |
| Entity Type | Sociedad Anonima |
| Registry Status | VIGENTE (Active) |
| Mercantile Folio | 155780464 |
| RUC | 155780464-2-2026 |
| Registration Date | 27 Feb 2026 |
| Registered Domicile | CALLE 55 ESTE, EDIFICIO SL55, PISO 21, OFICINA 3, PROVINCIA PANAMA |

---

## Acknowledgment

By acquiring, holding, staking, or using ZARIX tokens, participants acknowledge understanding of the token structure and ecosystem mechanics outlined in this document.

---

**End of Document**

*© 2026 ZARIX Protocol. All rights reserved.*
