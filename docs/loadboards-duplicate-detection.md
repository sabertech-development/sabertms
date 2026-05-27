# Load Boards Duplicate Detection

Load Boards duplicate detection compares local Saber load identity with STLoads provider identity before operators trust a board row, backfill link, repost, or reconciliation decision.

Backend contract: `LoadBoardDuplicateCandidate`, `LoadBoardDuplicateDetection`, `load_board_duplicate_detection(`, and `load_board_duplicate_key(`.

Required duplicate fields:

- `saber_load_id`
- `load_number`
- `lane`
- `customer_reference`
- `pickup_window`
- `delivery_window`
- `stloads_provider_record_id`

The duplicate key normalizes load number, origin, destination, customer reference, pickup window, delivery window, and STLoads provider record id. Pickup and delivery windows are bucketed to stable hour windows so small timestamp-format differences do not hide duplicates.

Duplicate detection is read-side and operator-visible. It must not create, publish, withdraw, close, requeue, retry, or mutate STLoads board records. It should warn or block unsafe workflows before duplicate handoffs, backfills, or reconciliations can create conflicting operator state.

STLoads remains the load board of record. Saber TMS owns the local duplicate evidence, route documentation, and operator-safe duplicate labels.
