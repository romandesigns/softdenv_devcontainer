"use client";

import { useEffect, useRef } from "react";
import {
  createChart,
  ColorType,
  type IChartApi,
  type Time,
  type LineData,
} from "lightweight-charts";

interface MiniChartProps {
  data: { time: string; value: number }[];
  color?: string;
  width?: number;
  height?: number;
}

export function MiniChart({
  data,
  color = "#3b82f6",
  width = 100,
  height = 32,
}: MiniChartProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const chartRef = useRef<IChartApi | null>(null);

  useEffect(() => {
    if (!containerRef.current || data.length === 0) return;

    const chart = createChart(containerRef.current, {
      width,
      height,
      layout: {
        background: { type: ColorType.Solid, color: "transparent" },
        textColor: "transparent",
      },
      grid: {
        vertLines: { visible: false },
        horzLines: { visible: false },
      },
      crosshair: {
        vertLine: { visible: false },
        horzLine: { visible: false },
      },
      rightPriceScale: { visible: false },
      timeScale: { visible: false },
      handleScroll: false,
      handleScale: false,
    });

    chartRef.current = chart;

    const lineSeries = chart.addLineSeries({
      color,
      lineWidth: 1,
      priceLineVisible: false,
      lastValueVisible: false,
      crosshairMarkerVisible: false,
    });

    const lineData: LineData<Time>[] = data.map((d) => ({
      time: d.time as Time,
      value: d.value,
    }));

    lineSeries.setData(lineData);
    chart.timeScale().fitContent();

    return () => {
      chart.remove();
    };
  }, [data, color, width, height]);

  return (
    <div
      ref={containerRef}
      style={{ width, height }}
      className="inline-block"
    />
  );
}
