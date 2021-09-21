# ADR-013: Portfolio Boundary Between ManyTongues and Diachron

## Status
Accepted

## Context
A neighboring repository (`diachron`) performs historical linguistic reconstruction, inferring dated language family trees and lexical borrowing from cognate wordlists. ManyTongues must establish and verify a clean architectural and functional separation.

## Decision
ManyTongues is scoped exclusively as a from-scratch neural and hybrid machine translation system operating on sentence and document inputs via learned Unigram subword vocabularies, Transformer encoder-decoder weights, direct/pivot routing, glossary constraints, and bilingual MT evaluation. No phylogenetic tree inference, cognate clustering, or historical dating code from `diachron` is reused or referenced at runtime.

## Consequences
- Every architectural contract, acceptance gate, and CLI/GUI workflow targets sentence/document translation and pair-matrix evaluation.
- The mandatory demonstration translates a code-switched product note directly and via a pivot path with constrained glossary terms and verified numeric preservation.
