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
    <div className="bg-zinc-900/40 backdrop-blur-md border border-zinc-800/80 rounded-2xl p-6 shadow-xl relative overflow-hidden group">
      <div className="mb-6">
        <h3 className="font-bold text-zinc-100 text-base">Cost Observability Engine</h3>
        <p className="text-zinc-500 text-xs mt-1">Aggregate USD expenditure categorized by deployed AI Models</p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
        {/* Expenditure Bar Chart */}
        <div className="h-60 w-full bg-zinc-950/20 rounded-xl p-4 border border-zinc-900">
          {modelAggregation.length > 0 ? (
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={modelAggregation}>
                <CartesianGrid strokeDasharray="3 3" stroke="#27272a" vertical={false} />
                <XAxis dataKey="model" stroke="#52525b" fontSize={9} tickLine={false} />
                <YAxis stroke="#52525b" fontSize={9} tickLine={false} />
                <Tooltip
                  contentStyle={{
                    backgroundColor: "#18181b",
                    borderColor: "#3f3f46",
                    borderRadius: "12px",
                    color: "#f4f4f5",
                    fontSize: "12px",
                  }}
                  formatter={(value) => [`$${value}`, "Cost"]}
                />
                <Bar dataKey="cost" fill="#818cf8" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          ) : (
            <div className="h-full flex items-center justify-center text-zinc-600 text-xs">
              No financial metrics logged in last 24 hours.
            </div>
          )}
        </div>

        {/* Live Transaction Ledger Table */}
        <div className="flex flex-col h-60">
          <p className="text-xs font-bold text-zinc-400 mb-3 uppercase tracking-wider">Live Transaction Log</p>
          <div className="flex-1 overflow-y-auto border border-zinc-900 rounded-xl bg-zinc-950/10">
            {entries.length > 0 ? (
              <table className="w-full text-left border-collapse text-xs">
                <thead>
                  <tr className="border-b border-zinc-800 bg-zinc-950/40 text-zinc-500 font-semibold">
                    <th className="p-3">Time</th>
                    <th className="p-3">Model</th>
                    <th className="p-3 text-right">Cost (USD)</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-zinc-900 font-mono">
                  {entries.slice(0, 5).map((entry, idx) => (
                    <tr key={idx} className="hover:bg-zinc-800/20 text-zinc-400 transition-colors">
                      <td className="p-3">{entry.created_at.split("T")[1]?.slice(0, 8) || entry.created_at}</td>
                      <td className="p-3 text-zinc-300 font-semibold">{entry.model}</td>
                      <td className="p-3 text-right text-indigo-400 font-bold">${entry.cost_usd.toFixed(5)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <div className="h-full flex items-center justify-center text-zinc-600 text-xs">
                Waiting for downstream responses...
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
