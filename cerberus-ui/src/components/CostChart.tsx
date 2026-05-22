"use client";

import React from "react";
import { BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer } from "recharts";

interface LedgerEntry {
  created_at: string;
  api_key: string;
  service: string;
  model: string;
  cost_usd: number;
}

interface CostChartProps {
  entries: LedgerEntry[];
}

export default function CostChart({ entries }: CostChartProps) {
  // Format aggregate model usage for a quick chart
  const modelAggregation = React.useMemo(() => {
    const aggregates: Record<string, number> = {};
    entries.forEach((e) => {
      aggregates[e.model] = (aggregates[e.model] || 0) + e.cost_usd;
    });
    return Object.entries(aggregates).map(([model, cost]) => ({
      model: model.length > 12 ? model.slice(0, 10) + ".." : model,
      cost: parseFloat(cost.toFixed(6)),
    }));
  }, [entries]);

  return (
    <div className="bg-white/80 backdrop-blur-md border border-zinc-200 rounded-2xl p-6 shadow-sm relative overflow-hidden group">
      <div className="mb-6">
        <h3 className="font-bold text-zinc-900 text-base">Cost Observability Engine</h3>
        <p className="text-zinc-500 text-xs mt-1">Aggregate USD expenditure categorized by deployed AI Models</p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
        {/* Expenditure Bar Chart */}
        <div className="h-60 w-full bg-white/50 rounded-xl p-4 border border-zinc-200">
          {modelAggregation.length > 0 ? (
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={modelAggregation}>
                <CartesianGrid strokeDasharray="3 3" stroke="#e4e4e7" vertical={false} />
                <XAxis dataKey="model" stroke="#71717a" fontSize={9} tickLine={false} />
                <YAxis stroke="#71717a" fontSize={9} tickLine={false} />
                <Tooltip
                  contentStyle={{
                    backgroundColor: "#ffffff",
                    borderColor: "#e4e4e7",
                    borderRadius: "12px",
                    color: "#18181b",
                    fontSize: "12px",
                    boxShadow: "0 4px 6px -1px rgb(0 0 0 / 0.1)"
                  }}
                  formatter={(value) => [`$${value}`, "Cost"]}
                />
                <Bar dataKey="cost" fill="#818cf8" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          ) : (
            <div className="h-full flex items-center justify-center text-zinc-500 text-xs">
              No financial metrics logged in last 24 hours.
            </div>
          )}
        </div>

        {/* Live Transaction Ledger Table */}
        <div className="flex flex-col h-60">
          <p className="text-xs font-bold text-zinc-600 mb-3 uppercase tracking-wider">Live Transaction Log</p>
          <div className="flex-1 overflow-y-auto border border-zinc-200 rounded-xl bg-zinc-50">
            {entries.length > 0 ? (
              <table className="w-full text-left border-collapse text-xs">
                <thead>
                  <tr className="border-b border-zinc-200 bg-zinc-100/50 text-zinc-500 font-semibold">
                    <th className="p-3">Time</th>
                    <th className="p-3">Model</th>
                    <th className="p-3 text-right">Cost (USD)</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-zinc-200 font-mono">
                  {entries.slice(0, 5).map((entry, idx) => (
                    <tr key={idx} className="hover:bg-zinc-100 text-zinc-600 transition-colors">
                      <td className="p-3">{entry.created_at.split("T")[1]?.slice(0, 8) || entry.created_at}</td>
                      <td className="p-3 text-zinc-800 font-semibold">{entry.model}</td>
                      <td className="p-3 text-right text-indigo-600 font-bold">${entry.cost_usd.toFixed(5)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <div className="h-full flex items-center justify-center text-zinc-500 text-xs">
                Waiting for downstream responses...
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
