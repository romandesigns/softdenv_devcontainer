use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalystEvent {
    pub id: Uuid,
    pub symbol: String,
    pub category: CatalystCategory,
    pub headline: String,
    pub source: CatalystSource,
    pub confidence: f32,
    pub raw_url: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum CatalystCategory {
    FdaApproval,
    ClinicalTrial,
    EarningsBeat,
    EarningsMiss,
    GuidanceRaise,
    GuidanceLower,
    MaterialAgreement,
    GovernmentContract,
    MergerAcquisition,
    Offering,
    AtmAgreement,
    ReverseSplit,
    AnalystUpgrade,
    AnalystDowngrade,
    InsiderBuying,
    InsiderSelling,
    SectorHype,
    SympatheticMove,
    UnusualVolume,
    DelistingNotice,
    Bankruptcy,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CatalystSource {
    Benzinga,
    SecEdgar,
    GlobeNewswire,
    PrNewswire,
    BusinessWire,
    Finnhub,
    ClinicalTrials,
    OpenFda,
    Manual,
}

impl CatalystCategory {
    pub fn news_strength(&self) -> f32 {
        match self {
            Self::FdaApproval => 20.0,
            Self::ClinicalTrial => 18.0,
            Self::EarningsBeat => 16.0,
            Self::GuidanceRaise => 15.0,
            Self::MergerAcquisition => 17.0,
            Self::GovernmentContract => 16.0,
            Self::MaterialAgreement => 14.0,
            Self::AnalystUpgrade => 10.0,
            Self::InsiderBuying => 12.0,
            Self::SectorHype => 8.0,
            Self::SympatheticMove => 6.0,
            Self::ReverseSplit => 5.0,
            Self::Offering | Self::AtmAgreement => 3.0,
            Self::EarningsMiss | Self::GuidanceLower => 2.0,
            Self::AnalystDowngrade | Self::InsiderSelling => 2.0,
            Self::DelistingNotice | Self::Bankruptcy => 1.0,
            Self::UnusualVolume => 4.0,
            Self::Unknown => 1.0,
        }
    }

    pub fn is_bullish(&self) -> bool {
        matches!(
            self,
            Self::FdaApproval
                | Self::ClinicalTrial
                | Self::EarningsBeat
                | Self::GuidanceRaise
                | Self::MergerAcquisition
                | Self::GovernmentContract
                | Self::MaterialAgreement
                | Self::AnalystUpgrade
                | Self::InsiderBuying
                | Self::SectorHype
                | Self::SympatheticMove
        )
    }

    pub fn is_risk(&self) -> bool {
        matches!(
            self,
            Self::Offering
                | Self::AtmAgreement
                | Self::DelistingNotice
                | Self::Bankruptcy
                | Self::EarningsMiss
                | Self::GuidanceLower
                | Self::InsiderSelling
        )
    }
}
