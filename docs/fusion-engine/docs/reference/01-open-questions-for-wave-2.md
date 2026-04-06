# Open Questions for Wave 2+

These questions are intentionally deferred beyond MVP but should stay visible.

## Signature-aware correlation
- how should embeddings be stored and versioned?
- how should signature confidence interact with kinematic confidence?
- which sensor pathways can contribute signature evidence?

## Synchronous global correlation
- when is blocking correlation worth the latency cost?
- should some deployments use hybrid sync/async modes?

## Dynamic partitioning
- under what traffic conditions is dynamic clustering superior to static sectors?
- how can dynamic boundaries remain replay-friendly?

## Richer occlusion
- how should terrain and line-of-sight models be integrated?
- can weather-driven visibility degradation become a first-class signal?

## Trust evolution
- should trust score changes be evented explicitly?
- should the system distinguish source trust from observation trust?

## Expanded classes and models
- what additional model sets are needed for other domains?
- when should specialized particle-filter or multi-modal estimators be introduced?
