# UniProof

## Project Title

UniProof — Student Event Attendance Badge

## Project Description

UniProof is a decentralized smart contract platform designed to record and verify student attendance at university events, workshops, and seminars.

Built using Soroban on the Stellar blockchain, this project allows students to check in with their Stellar Testnet wallet and receive a simple on-chain attendance badge. Each wallet can only check in once, helping prevent duplicate attendance records while keeping the participation data transparent and verifiable.

The project demonstrates how blockchain can be used beyond cryptocurrency, especially for proof-of-attendance, student activity records, certificates, and event verification.

## Project Vision

The vision of UniProof is to provide universities, student clubs, and event organizers with a transparent and decentralized way to record student participation.

Instead of relying only on centralized systems such as Google Forms, paper checklists, or private databases, UniProof stores attendance status on-chain through a smart contract. This improves trust, auditability, and verification for both students and organizers.

In the future, this idea can be extended into blockchain-based certificates, student achievement badges, event rewards, and university activity portfolios.

## Key Features

### Event Initialization

The event organizer can initialize the smart contract with an event name, such as a workshop, seminar, or university activity.

### Student Check-in

Students can check in using their Stellar Testnet wallet address. The wallet must sign the transaction before the attendance record is accepted.

### Duplicate Check-in Prevention

Each wallet address can only check in once. If the same student wallet tries to check in again, the contract will reject the duplicate attempt.

### On-chain Attendance Badge

After a successful check-in, the contract stores a simple badge label or student name linked to the student wallet address.

### Attendance Verification

Anyone can query the contract to verify whether a specific wallet has checked in.

### Transparent Records

The total number of successful check-ins can be viewed publicly, making the attendance record transparent and auditable.

### Stellar Testnet Deployment

The contract can be deployed on Stellar Testnet and verified using the Contract ID on Stellar Expert.

## Usage Instructions

### 1. Create a Testnet Wallet

Create or open a Freighter wallet and switch it to Stellar Testnet.

### 2. Open Soroban Studio

Go to Soroban Studio and connect the Freighter Testnet wallet.

### 3. Build the Contract

Paste the smart contract code into `lib.rs`, then build the contract in Soroban Studio.

### 4. Deploy the Contract

Deploy the contract to Stellar Testnet.

### 5. Initialize the Event

Call the `init` function and provide the event name.

Example:

```text
Stellar UniTour 2026
```

### 6. Student Check-in

Call the `check_in` function using the student wallet address and student name.

Example:

```text
student: YOUR_TESTNET_WALLET_ADDRESS
student_name: Le Trong Tin
```

### 7. Query Attendance Status

Call `has_checked_in` to verify whether a wallet has already checked in.

### 8. View Badge

Call `get_badge` to view the badge or student name linked to a wallet address.

### 9. Check Total Attendance

Call `total_checkins` to view the total number of successful check-ins.

### 10. Verify on Stellar Expert

Copy the deployed Contract ID and paste it into Stellar Expert to view the contract on Stellar Testnet.

## Smart Contract Functions

### `init(event_name: String)`

Initializes the event name for the attendance system.

### `check_in(student: Address, student_name: String) -> bool`

Allows a student to check in using their Stellar wallet.

The student must authorize the transaction with their wallet.

Returns:

```text
true
```

if the check-in is successful.

Returns:

```text
false
```

if the wallet has already checked in.

### `has_checked_in(student: Address) -> bool`

Checks whether a student wallet has already completed check-in.

### `get_badge(student: Address) -> String`

Returns the badge label or student name linked to the wallet address.

### `total_checkins() -> u32`

Returns the total number of successful check-ins.

### `event_name() -> String`

Returns the initialized event name.

## Future Scope

### Organizer Authorization

Add admin-only permission so only the event organizer can initialize or manage the event.

### Multiple Events

Support multiple events under one contract, allowing each event to have its own attendance list.

### Timestamped Attendance

Store the check-in time for each student to support better verification and reporting.

### Certificate Integration

Generate blockchain-based certificates or proof-of-attendance badges for students.

### Frontend dApp

Build a user-friendly web interface where students can connect Freighter wallet and check in easily.

### QR Code Check-in

Allow students to scan a QR code at the event venue to trigger the check-in function.

### Event Analytics

Add dashboards for organizers to view attendance numbers, participant lists, and activity statistics.

### Reward System

Integrate a point or reward system for students who participate in multiple university activities.

## Technology Stack

* Rust
* Soroban SDK
* Stellar Blockchain
* Stellar Testnet
* Freighter Wallet
* Soroban Studio
* Stellar Expert
* Cryptographic signing
* On-chain state management

## Contribution

Community contributions are welcome from blockchain developers, Stellar developers, university students, and event organizers.

To contribute:

1. Fork this repository.
2. Create a new feature branch.
3. Commit your changes.
4. Submit a pull request for review.

Contributions can include smart contract improvements, frontend integration, documentation updates, test cases, event dashboard features, and attendance verification tools.

## License

This project is licensed under the MIT License.

## Contract Detail

**Network:** Stellar Testnet

**Contract ID:**

# UniProof

## Project Title

UniProof — Student Event Attendance Badge

## Project Description

UniProof is a decentralized smart contract platform designed to record and verify student attendance at university events, workshops, and seminars.

Built using Soroban on the Stellar blockchain, this project allows students to check in with their Stellar Testnet wallet and receive a simple on-chain attendance badge. Each wallet can only check in once, helping prevent duplicate attendance records while keeping the participation data transparent and verifiable.

The project demonstrates how blockchain can be used beyond cryptocurrency, especially for proof-of-attendance, student activity records, certificates, and event verification.

## Project Vision

The vision of UniProof is to provide universities, student clubs, and event organizers with a transparent and decentralized way to record student participation.

Instead of relying only on centralized systems such as Google Forms, paper checklists, or private databases, UniProof stores attendance status on-chain through a smart contract. This improves trust, auditability, and verification for both students and organizers.

In the future, this idea can be extended into blockchain-based certificates, student achievement badges, event rewards, and university activity portfolios.

## Key Features

### Event Initialization

The event organizer can initialize the smart contract with an event name, such as a workshop, seminar, or university activity.

### Student Check-in

Students can check in using their Stellar Testnet wallet address. The wallet must sign the transaction before the attendance record is accepted.

### Duplicate Check-in Prevention

Each wallet address can only check in once. If the same student wallet tries to check in again, the contract will reject the duplicate attempt.

### On-chain Attendance Badge

After a successful check-in, the contract stores a simple badge label or student name linked to the student wallet address.

### Attendance Verification

Anyone can query the contract to verify whether a specific wallet has checked in.

### Transparent Records

The total number of successful check-ins can be viewed publicly, making the attendance record transparent and auditable.

### Stellar Testnet Deployment

The contract can be deployed on Stellar Testnet and verified using the Contract ID on Stellar Expert.

## Usage Instructions

### 1. Create a Testnet Wallet

Create or open a Freighter wallet and switch it to Stellar Testnet.

### 2. Open Soroban Studio

Go to Soroban Studio and connect the Freighter Testnet wallet.

### 3. Build the Contract

Paste the smart contract code into `lib.rs`, then build the contract in Soroban Studio.

### 4. Deploy the Contract

Deploy the contract to Stellar Testnet.

### 5. Initialize the Event

Call the `init` function and provide the event name.

Example:

```text
Stellar UniTour 2026
```

### 6. Student Check-in

Call the `check_in` function using the student wallet address and student name.

Example:

```text
student: YOUR_TESTNET_WALLET_ADDRESS
student_name: Le Trong Tin
```

### 7. Query Attendance Status

Call `has_checked_in` to verify whether a wallet has already checked in.

### 8. View Badge

Call `get_badge` to view the badge or student name linked to a wallet address.

### 9. Check Total Attendance

Call `total_checkins` to view the total number of successful check-ins.

### 10. Verify on Stellar Expert

Copy the deployed Contract ID and paste it into Stellar Expert to view the contract on Stellar Testnet.

## Smart Contract Functions

### `init(event_name: String)`

Initializes the event name for the attendance system.

### `check_in(student: Address, student_name: String) -> bool`

Allows a student to check in using their Stellar wallet.

The student must authorize the transaction with their wallet.

Returns:

```text
true
```

if the check-in is successful.

Returns:

```text
false
```

if the wallet has already checked in.

### `has_checked_in(student: Address) -> bool`

Checks whether a student wallet has already completed check-in.

### `get_badge(student: Address) -> String`

Returns the badge label or student name linked to the wallet address.

### `total_checkins() -> u32`

Returns the total number of successful check-ins.

### `event_name() -> String`

Returns the initialized event name.

## Future Scope

### Organizer Authorization

Add admin-only permission so only the event organizer can initialize or manage the event.

### Multiple Events

Support multiple events under one contract, allowing each event to have its own attendance list.

### Timestamped Attendance

Store the check-in time for each student to support better verification and reporting.

### Certificate Integration

Generate blockchain-based certificates or proof-of-attendance badges for students.

### Frontend dApp

Build a user-friendly web interface where students can connect Freighter wallet and check in easily.

### QR Code Check-in

Allow students to scan a QR code at the event venue to trigger the check-in function.

### Event Analytics

Add dashboards for organizers to view attendance numbers, participant lists, and activity statistics.

### Reward System

Integrate a point or reward system for students who participate in multiple university activities.

## Technology Stack

* Rust
* Soroban SDK
* Stellar Blockchain
* Stellar Testnet
* Freighter Wallet
* Soroban Studio
* Stellar Expert
* Cryptographic signing
* On-chain state management

## Contribution

Community contributions are welcome from blockchain developers, Stellar developers, university students, and event organizers.

To contribute:

1. Fork this repository.
2. Create a new feature branch.
3. Commit your changes.
4. Submit a pull request for review.

Contributions can include smart contract improvements, frontend integration, documentation updates, test cases, event dashboard features, and attendance verification tools.

## License

This project is licensed under the MIT License.

## Contract Detail

##Network:** Stellar Testnet

##Contract ID
CAGECGK3XJJEA2L2SDG4PQLP6YIWKFWRVGCZO2AI2ZCAWKYXXFS2DWHX
