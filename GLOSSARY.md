# Juggler

Juggler coordinates builds for Solana projects that include JavaScript build steps.

## Language

**Project**:
A collection of one or more Solana **Programs** and at least one JavaScript build step, built together as a unit.

**Program**:
A deployable Solana component of a **Project**.

**Program Assets**:
The compiled executable and identity keypair for a **Program**.

**Build Pipeline**:
The sequence that prepares **Program Assets** for every **Program** before running the **Project**’s **Build Script** once.

**Build Script**:
The package script named `build` that defines a **Project**’s JavaScript build steps.

**Package Manager**:
The tool a **Project** uses to run its JavaScript package scripts.
_Avoid_: Node runtime, JavaScript runtime
