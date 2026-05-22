"use client";

import React, { useState, useEffect } from "react";
import { Activity, BarChart3, Database, ShieldAlert, Zap, Globe, RefreshCw } from "lucide-react";
import Sidebar from "@/components/Sidebar";
import StatCard from "@/components/StatCard";
import ServiceStatus from "@/components/ServiceStatus";
import TrafficChart from "@/components/TrafficChart";
import CostChart from "@/components/CostChart";
import ApiKeysManager from "@/components/ApiKeysManager";

// Type definitions matching rust server endpoints
interface RpsMetric {
  time: string;
  routed: number;
  blocked: number;
}

interface LedgerEntry {
  created_at: string;
  api_key: string;
  service: string;
  model: string;
  cost_usd: number;
}

interface CostSummary {
  total_usd: number;
  total_requests: number;
}

export default function Dashboard() {
  const [metrics, setMetrics] = useState<RpsMetric[]>([]);
  const [ledgerEntries, setLedgerEntries] = useState<LedgerEntry[]>([]);
  const [costSummary, setCostSummary] = useState<CostSummary>({ total_usd: 0, total_requests: 0 });
  const [circuitState, setCircuitState] = useState<"CLOSED" | "OPEN" | "HALF-OPEN">("CLOSED");
  const [dbStatus, setDbStatus] = useState<string>("disconnected");
  const [redisStatus, setRedisStatus] = useState<string>("disconnected");
  const [isConnected, setIsConnected] = useState(false);
  const [isRefreshing, setIsRefreshing] = useState(false);

  // Generate gorgeous mock fallback data to showcase visual styles offline
  const generateMockData = () => {
    const mockMetrics: RpsMetric[] = [];
    const now = new Date();
    for (let i = 59; i >= 0; i--) {
      const d = new Date(now.getTime() - i * 1000);
      const timeStr = d.toTimeString().split(" ")[0];
      mockMetrics.push({
        time: timeStr,
        routed: Math.floor(Math.sin(i / 5) * 5) + 12 + Math.floor(Math.random() * 4),
        blocked: Math.random() > 0.85 ? Math.floor(Math.random() * 3) + 1 : 0,
      });
    }

    const mockEntries: LedgerEntry[] = [
      { created_at: "2026-05-22T10:09:00Z", api_key: "free_key_...", service: "OpenAI", model: "gpt-4o", cost_usd: 0.00350 },
      { created_at: "2026-05-22T10:08:45Z", api_key: "pro_key_...", service: "OpenAI", model: "gpt-4-turbo", cost_usd: 0.01250 },
      { created_at: "2026-05-22T10:08:30Z", api_key: "enterprise_key_...", service: "OpenAI", model: "gpt-3.5-turbo", cost_usd: 0.00045 },
      { created_at: "2026-05-22T10:08:15Z", api_key: "free_key_...", service: "OpenAI", model: "gpt-4o", cost_usd: 0.00350 },
      { created_at: "2026-05-22T10:08:00Z", api_key: "pro_key_...", service: "OpenAI", model: "gpt-4-turbo", cost_usd: 0.01250 },
    ];

    setMetrics(mockMetrics);
    setLedgerEntries(mockEntries);
    setCostSummary({ total_usd: 0.03245, total_requests: 483 });
    setCircuitState("CLOSED");
    setDbStatus("operational (mocked)");
    setRedisStatus("operational (mocked)");
    setIsConnected(false);
  };

  const fetchWithTimeout = async (url: string, timeoutMs = 1500) => {
    const controller = new AbortController();
    const id = setTimeout(() => controller.abort(), timeoutMs);
    try {
      const response = await fetch(url, { signal: controller.signal });
      clearTimeout(id);
      return response;
    } catch (error) {
      clearTimeout(id);
      throw error;
    }
  };

  const fetchDashboardData = async () => {
    setIsRefreshing(true);
    try {
      // 1. Fetch live metrics
      const metricsRes = await fetchWithTimeout("http://localhost:8081/api/metrics");
      if (!metricsRes.ok) throw new Error("Metrics offline");
      const metricsData = await metricsRes.json();
 
      // 2. Fetch cost ledger
      const costRes = await fetchWithTimeout("http://localhost:8081/api/cost-ledger");
      if (!costRes.ok) throw new Error("Cost ledger offline");
      const costData = await costRes.json();
 
      // 3. Fetch general health
      const healthRes = await fetchWithTimeout("http://localhost:8081/api/health");
      if (!healthRes.ok) throw new Error("Health check offline");
      const healthData = await healthRes.json();
 
      setMetrics(metricsData);
      setLedgerEntries(costData.entries);
      setCostSummary(costData.summary);
      setCircuitState(healthData.circuit_breaker);
      setDbStatus(healthData.database);
      setRedisStatus(healthData.redis);
      setIsConnected(true);
    } catch (err) {
      console.warn("Backend API is currently offline or timed out. Showing high-fidelity simulated telemetry metrics.", err);
      if (metrics.length === 0) {
        generateMockData();
      }
    } finally {
      setIsRefreshing(false);
    }
  };

  useEffect(() => {
    fetchDashboardData();
    // Establish real-time telemetry polling interval (2 seconds)
    const interval = setInterval(fetchDashboardData, 2000);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className="flex min-h-screen bg-zinc-950 text-zinc-50 font-sans grid-bg">
      {/* Sidebar Navigation */}
      <Sidebar />

      {/* Main Panel Area */}
      <main className="flex-1 pl-64 min-h-screen p-8">
        {/* Header Section */}
        <header className="flex justify-between items-center mb-8 border-b border-zinc-900 pb-6">
          <div>
            <h2 className="text-2xl font-bold tracking-tight text-zinc-100">Gateway Telemetry</h2>
            <p className="text-xs text-zinc-500 mt-1">Real-time status monitor and financial burn analysis</p>
          </div>

          <div className="flex items-center gap-4">
            {/* Live Connection Banner */}
            <div className={`flex items-center gap-2 px-3.5 py-1.5 rounded-full border text-xs font-medium ${
              isConnected 
                ? "bg-emerald-500/10 border-emerald-500/20 text-emerald-400" 
                : "bg-amber-500/10 border-amber-500/20 text-amber-400"
            }`}>
              <Globe className={`h-4.5 w-4.5 ${isConnected ? "animate-pulse" : ""}`} />
              {isConnected ? "Live: cerberus-dash connected" : "Simulation: Fallback Active"}
            </div>

            <button 
              onClick={fetchDashboardData}
              className="p-2.5 rounded-xl border border-zinc-800 bg-zinc-900/50 hover:bg-zinc-800 transition-colors text-zinc-400 hover:text-zinc-200 group"
            >
              <RefreshCw className={`h-4 w-4 ${isRefreshing ? "animate-spin" : "group-hover:rotate-45 transition-transform"}`} />
            </button>
          </div>
        </header>

        {/* Statistical Summary Cards */}
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
          <StatCard
            title="Gateway Throughput"
            value={`${(metrics[metrics.length - 1]?.routed || 0) + (metrics[metrics.length - 1]?.blocked || 0)} req`}
            subtext="Total requests routed in the last second"
            trend={isConnected ? "Live data" : "Simulated"}
            trendType={isConnected ? "positive" : "neutral"}
            icon={Activity}
            accentColor="indigo"
          />
          <StatCard
            title="Total Routed Vol"
            value={costSummary.total_requests}
            subtext="Requests successfully proxied in 24 hours"
            trend="+12.4% total"
            trendType="positive"
            icon={Database}
            accentColor="emerald"
          />
          <StatCard
            title="Total Spend (USD)"
            value={`$${costSummary.total_usd.toFixed(4)}`}
            subtext="Estimated API transaction dollar costs"
            trend="OpenAI Pricing"
            trendType="neutral"
            icon={BarChart3}
            accentColor="amber"
          />
          <StatCard
            title="Blocked Traffic"
            value={metrics.reduce((acc, curr) => acc + curr.blocked, 0)}
            subtext="Requests blocked by Rate limits or Breakers"
            trend={metrics.some(m => m.blocked > 0) ? "Active blocks" : "Healthy"}
            trendType={metrics.some(m => m.blocked > 0) ? "negative" : "positive"}
            icon={ShieldAlert}
            accentColor="rose"
          />
        </div>

        {/* Real-time graphs and telemetry monitors */}
        <div className="grid grid-cols-1 xl:grid-cols-3 gap-8 mb-8">
          <div className="xl:col-span-2">
            <TrafficChart data={metrics} />
          </div>
          <div>
            <ServiceStatus state={circuitState} />
            
            {/* Database Dependency Status card */}
            <div className="bg-zinc-900/40 backdrop-blur-md border border-zinc-800/80 rounded-2xl p-6 shadow-xl mt-6">
              <h3 className="font-bold text-zinc-100 text-sm mb-4">Connection Services</h3>
              <div className="space-y-3.5">
                <div className="flex justify-between items-center text-xs">
                  <span className="text-zinc-500 font-medium">PostgreSQL Persistence</span>
                  <span className={`px-2 py-0.5 rounded-md font-semibold border ${
                    dbStatus.includes("operational") || dbStatus === "connected"
                      ? "bg-emerald-500/10 border-emerald-500/10 text-emerald-400"
                      : "bg-rose-500/10 border-rose-500/10 text-rose-400"
                  }`}>{dbStatus}</span>
                </div>
                <div className="flex justify-between items-center text-xs">
                  <span className="text-zinc-500 font-medium">Redis Distributed Cache</span>
                  <span className={`px-2 py-0.5 rounded-md font-semibold border ${
                    redisStatus.includes("operational") || redisStatus === "connected"
                      ? "bg-emerald-500/10 border-emerald-500/10 text-emerald-400"
                      : "bg-rose-500/10 border-rose-500/10 text-rose-400"
                  }`}>{redisStatus}</span>
                </div>
              </div>
            </div>

            {/* API Credentials Manager */}
            <div className="mt-6">
              <ApiKeysManager />
            </div>
          </div>
        </div>

        {/* Cost ledgers */}
        <div className="w-full">
          <CostChart entries={ledgerEntries} />
        </div>
      </main>
    </div>
  );
}
