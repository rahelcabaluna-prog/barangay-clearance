# Barangay Clearance Chain

## One-line Description
A Stellar-based digital barangay clearance system that replaces paper-based verification with instant on-chain validation for Philippine MSMEs and government offices.

## Problem
Maria, a small business owner in Manila, Philippines, needs to present physical barangay clearance certificates to 4 different government offices every 6 months, wasting 8 hours and ₱2,500 in transportation and processing fees due to manual verification and paper-based coordination between barangays.

## Solution
Maria requests and receives a verifiable digital barangay clearance via Stellar, stored as a Soroban contract state that any government office can instantly verify on-chain, eliminating physical visits while maintaining tamper-proof records through Stellar's fast finality and low transaction costs.

## Timeline
- **Week 1**: Smart contract development (core functions: request, approve, verify, revoke)
- **Week 2**: Frontend integration (React/Next.js mobile app with QR scanning)
- **Week 3**: Testing (unit tests + testnet deployment with 5 barangays)
- **Week 4**: Demo prep & user feedback from 3 barangay secretaries

## Stellar Features Used
- **Soroban Smart Contracts**: Verification logic and clearance state management
- **Custom Tokens**: Digital clearance certificates as assets on Stellar
- **Trustlines**: Government offices establish trust with issuing barangays
- **Clawback/Compliance**: Revoke expired or invalid clearances

## Vision and Purpose
We envision a Philippines where government transactions are digital-first, transparent, and frictionless. This system reduces corruption opportunities, saves citizens 8-12 hours per clearance, and provides an immutable audit trail for accountability. Our immediate goal is onboarding 10 barangays in Metro Manila within the first 3 months.

## Prerequisites
- Rust (1.70+)
- Soroban CLI (20.0.0+)
- Node.js 18+ (for frontend)

## How to Build
```bash
soroban contract build

✅ Transaction submitted successfully!
🔗 https://stellar.expert/explorer/testnet/tx/a966e584191c8a705747b796df555c4c674108659b7e01a51cf90ee9900af978
🔗 https://lab.stellar.org/r/testnet/contract/CA5QZT3FQEPMLVZSUWXYLUJWPMTWQ6TCYKRNJ255H4ICTME3BWOUS3XK
✅ Deployed!
CA5QZT3FQEPMLVZSUWXYLUJWPMTWQ6TCYKRNJ255H4ICTME3BWOUS3XK