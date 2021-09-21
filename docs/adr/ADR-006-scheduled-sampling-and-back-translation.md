# ADR-006: Temperature-Scheduled Multilingual Sampling and Back-Translation

## Status
Accepted

## Context
Uniform sampling across high-resource and low-resource language pairs underfits rare scripts (`mar_Deva`, `pes_Arab`, `swh_Latn`), while aggressive oversampling early in training causes overfitting on low-resource pairs before shared syntax stabilizes.

## Decision
`python/manytongues_ml/train.py` implements temperature annealing where pair sampling probability follows $p_l \propto |D_l|^{1/T}$ with $T$ linearly interpolated from `1.0` to `2.5` across optimizer steps. At the training midpoint, `generate_back_translations` translates held-aside rights-cleared English segments into low-resource targets, filters candidates by length-ratio bounds, and mixes reverse pairs into the second half of training.

## Consequences
- High-resource pairs stabilize shared encoder-decoder attention early, while low-resource trajectories receive balanced gradient updates later in training.
- Back-translation records carry explicit `is_back_translated: true` provenance flags and remain strictly bounded to rights-cleared sources.
- Three independent random seeds (`17`, `42`, `99`) quantify training variance on equal held-out data.
