import os
import logging
import numpy as np

logger = logging.getLogger("similarity")

try:
    import lancedb
    HAS_LANCEDB = True
except ImportError:
    HAS_LANCEDB = False
    logger.warning("lancedb not available, falling back to in-memory similarity")

try:
    from sentence_transformers import SentenceTransformer
    HAS_SBERT = True
except ImportError:
    HAS_SBERT = False
    logger.warning("sentence-transformers not available")


class RunnerVectorStore:
    def __init__(self, db_path: str | None = None):
        self.db_path = db_path or os.environ.get(
            "VECTOR_DB_PATH", "/tmp/wavyscreener_vectors"
        )
        self.model: SentenceTransformer | None = None
        self.db = None
        self.table = None
        self._memory_store: list[dict] = []

    def initialize(self):
        if HAS_SBERT:
            self.model = SentenceTransformer("all-MiniLM-L6-v2")
            logger.info("Loaded sentence-transformers model")

        if HAS_LANCEDB:
            self.db = lancedb.connect(self.db_path)
            try:
                self.table = self.db.open_table("runners")
                logger.info(f"Opened existing runners table with {self.table.count_rows()} rows")
            except Exception:
                logger.info("No existing runners table, will create on first insert")
        else:
            logger.info("Using in-memory vector store")

    def encode(self, text: str) -> list[float]:
        if self.model is None:
            return [0.0] * 384
        return self.model.encode(text).tolist()

    def add_runner(self, runner: dict):
        headline = runner.get("headline", "")
        vector = self.encode(headline)
        record = {
            "vector": vector,
            "symbol": runner.get("symbol", ""),
            "headline": headline,
            "category": runner.get("category", "unknown"),
            "move_pct": runner.get("move_pct", 0.0),
            "relative_volume": runner.get("relative_volume", 0.0),
            "float_shares": runner.get("float_shares", 0.0),
            "score": runner.get("score", 0.0),
            "timestamp": runner.get("timestamp", ""),
        }

        if self.db and HAS_LANCEDB:
            if self.table is None:
                self.table = self.db.create_table("runners", [record])
            else:
                self.table.add([record])
        else:
            self._memory_store.append(record)

    def find_similar(self, headline: str, limit: int = 5) -> list[dict]:
        query_vector = self.encode(headline)

        if self.table and HAS_LANCEDB:
            results = (
                self.table.search(query_vector)
                .limit(limit)
                .to_list()
            )
            return [
                {
                    "symbol": r["symbol"],
                    "headline": r["headline"],
                    "category": r["category"],
                    "move_pct": r["move_pct"],
                    "relative_volume": r["relative_volume"],
                    "score": r["score"],
                    "distance": r.get("_distance", 0),
                }
                for r in results
            ]
        else:
            return self._memory_search(query_vector, limit)

    def _memory_search(self, query_vec: list[float], limit: int) -> list[dict]:
        if not self._memory_store:
            return []

        q = np.array(query_vec)
        scored = []
        for record in self._memory_store:
            v = np.array(record["vector"])
            if np.linalg.norm(q) == 0 or np.linalg.norm(v) == 0:
                dist = 1.0
            else:
                dist = 1.0 - float(np.dot(q, v) / (np.linalg.norm(q) * np.linalg.norm(v)))
            scored.append((dist, record))

        scored.sort(key=lambda x: x[0])
        return [
            {
                "symbol": r["symbol"],
                "headline": r["headline"],
                "category": r["category"],
                "move_pct": r["move_pct"],
                "relative_volume": r["relative_volume"],
                "score": r["score"],
                "distance": d,
            }
            for d, r in scored[:limit]
        ]

    def count(self) -> int:
        if self.table and HAS_LANCEDB:
            return self.table.count_rows()
        return len(self._memory_store)
