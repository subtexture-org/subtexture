# Pythia Documentation

This directory contains the architecture specifications, cache lifecycle designs, and CLI guides for **Pythia** (`repolex-ai/pythia`).

---

## Documents in this Directory

* [`2026_08_30_PYTHIA_NEURAL_CACHE_ARCHITECTURE.md`](./2026_08_30_PYTHIA_NEURAL_CACHE_ARCHITECTURE.md)  
  *The foundational architecture specification detailing the Two-Tier design, Context Cache layering, ontology injection, freshness receipts, and fleet lifecycle.*

---

## Quick Reference

| Action | Command |
| :--- | :--- |
| **Check Fleet Freshness** | `pythia cache status` |
| **Configure API Key** | `pythia config --api-key <KEY>` |
| **Ask Active Soul** | `pythia ask "<question>"` |
| **Ask Entire Fleet** | `pythia ask --all "<question>"` |
| **Ask Specific Soul** | `pythia --soul <name> ask "<question>"` |
