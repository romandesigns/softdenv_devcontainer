import logging
import os
from contextlib import asynccontextmanager

from fastapi import FastAPI
from pydantic import BaseModel

from .offering_detector import detect_offering
from .dilution_risk import assess_dilution
from .summarizer import summarize_filing

logger = logging.getLogger("filing_analyzer")


@asynccontextmanager
async def lifespan(app: FastAPI):
    logger.info("Filing analyzer ready")
    yield


app = FastAPI(title="WavyScreener Filing Analyzer", lifespan=lifespan)


class AnalyzeFilingRequest(BaseModel):
    text: str
    filing_type: str = "8-K"
    current_price: float | None = None


class AnalyzeFilingResponse(BaseModel):
    has_offering: bool
    has_dilution_risk: bool
    has_reverse_split: bool
    has_material_agreement: bool
    has_merger: bool
    risk_flags: list[str]
    dilution_risk_level: str
    dilution_risk_score: int
    offering_price: float | None
    shares_offered: float | None
    warrant_shares: float | None
    summary: dict


@app.post("/analyze", response_model=AnalyzeFilingResponse)
async def analyze_filing(req: AnalyzeFilingRequest):
    offering = detect_offering(req.text)
    dilution = assess_dilution(req.text, req.current_price)
    summary = summarize_filing(req.text, req.filing_type)

    return AnalyzeFilingResponse(
        has_offering=offering["has_offering"],
        has_dilution_risk=offering["has_dilution_risk"],
        has_reverse_split=offering["has_reverse_split"],
        has_material_agreement=offering["has_material_agreement"],
        has_merger=offering["has_merger"],
        risk_flags=offering["risk_flags"],
        dilution_risk_level=dilution["risk_level"],
        dilution_risk_score=dilution["risk_score"],
        offering_price=dilution["offering_price"],
        shares_offered=dilution["shares_offered"],
        warrant_shares=dilution["warrant_shares"],
        summary=summary,
    )


@app.get("/health")
async def health():
    return {"status": "ok"}


def main():
    import uvicorn
    port = int(os.environ.get("FILING_ANALYZER_PORT", "8091"))
    uvicorn.run(app, host="0.0.0.0", port=port, log_level="info")


if __name__ == "__main__":
    main()
