import logging
import os
from contextlib import asynccontextmanager

from fastapi import FastAPI
from pydantic import BaseModel

from .vector_store import RunnerVectorStore

logger = logging.getLogger("similarity")

store: RunnerVectorStore | None = None


@asynccontextmanager
async def lifespan(app: FastAPI):
    global store
    store = RunnerVectorStore()
    store.initialize()
    logger.info(f"Similarity engine ready, {store.count()} runners in store")
    yield
    logger.info("Shutting down similarity engine")


app = FastAPI(title="WavyScreener Similarity Engine", lifespan=lifespan)


class RunnerRecord(BaseModel):
    symbol: str
    headline: str
    category: str = "unknown"
    move_pct: float = 0.0
    relative_volume: float = 0.0
    float_shares: float = 0.0
    score: float = 0.0
    timestamp: str = ""


class SimilarRequest(BaseModel):
    headline: str
    limit: int = 5


class SimilarResult(BaseModel):
    symbol: str
    headline: str
    category: str
    move_pct: float
    relative_volume: float
    score: float
    distance: float


class SimilarResponse(BaseModel):
    results: list[SimilarResult]


@app.post("/add")
async def add_runner(runner: RunnerRecord):
    store.add_runner(runner.model_dump())
    return {"status": "ok", "total_runners": store.count()}


@app.post("/similar", response_model=SimilarResponse)
async def find_similar(req: SimilarRequest):
    results = store.find_similar(req.headline, req.limit)
    return SimilarResponse(results=[SimilarResult(**r) for r in results])


@app.get("/health")
async def health():
    return {"status": "ok", "total_runners": store.count() if store else 0}


def main():
    import uvicorn
    port = int(os.environ.get("SIMILARITY_PORT", "8092"))
    uvicorn.run(app, host="0.0.0.0", port=port, log_level="info")


if __name__ == "__main__":
    main()
