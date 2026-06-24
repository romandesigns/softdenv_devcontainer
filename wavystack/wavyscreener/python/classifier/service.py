import json
import logging
import os
from contextlib import asynccontextmanager

from fastapi import FastAPI
from pydantic import BaseModel

from .models import CatalystClassifier

logger = logging.getLogger("classifier")

classifier: CatalystClassifier | None = None


@asynccontextmanager
async def lifespan(app: FastAPI):
    global classifier
    logger.info("Loading catalyst classifier models...")
    classifier = CatalystClassifier()
    logger.info("Classifier ready")
    yield
    logger.info("Shutting down classifier")


app = FastAPI(title="WavyScreener Catalyst Classifier", lifespan=lifespan)


class ClassifyRequest(BaseModel):
    headline: str
    symbol: str | None = None


class ClassifyResponse(BaseModel):
    category: str
    confidence: float
    sentiment: str
    sentiment_score: float
    is_bullish: bool


class BatchClassifyRequest(BaseModel):
    headlines: list[ClassifyRequest]


class BatchClassifyResponse(BaseModel):
    results: list[ClassifyResponse]


@app.post("/classify", response_model=ClassifyResponse)
async def classify_headline(req: ClassifyRequest):
    result = classifier.classify(req.headline)
    return ClassifyResponse(**result)


@app.post("/classify/batch", response_model=BatchClassifyResponse)
async def classify_batch(req: BatchClassifyRequest):
    results = []
    for item in req.headlines:
        result = classifier.classify(item.headline)
        results.append(ClassifyResponse(**result))
    return BatchClassifyResponse(results=results)


@app.get("/health")
async def health():
    return {"status": "ok", "model_loaded": classifier is not None}


def main():
    import uvicorn
    port = int(os.environ.get("CLASSIFIER_PORT", "8090"))
    uvicorn.run(app, host="0.0.0.0", port=port, log_level="info")


if __name__ == "__main__":
    main()
