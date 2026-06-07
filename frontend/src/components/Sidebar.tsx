import type { ContainerInfo, ActiveFilters } from "../types";

export function Sidebar({
  containers,
  knownKeys,
  filters,
  keyValues,
  onContainerChange,
  onKeyFilterChange,
}: {
  containers: ContainerInfo[];
  knownKeys: Record<string, string[]>;
  filters: ActiveFilters;
  keyValues: Record<string, string[]>;
  onContainerChange: (id: string | null) => void;
  onKeyFilterChange: (key: string, value: string) => void;
}) {
  const activeKeys = filters.containerId
    ? knownKeys[filters.containerId] ?? []
    : Object.values(knownKeys).flat().filter((k, i, a) => a.indexOf(k) === i).sort();

  return (
    <aside className="flex w-64 shrink-0 flex-col gap-4 overflow-y-auto border-r border-gray-800 p-3">
      {/* Container selector */}
      <section>
        <h3 className="mb-1.5 text-xs font-semibold uppercase tracking-wider text-gray-500">
          Container
        </h3>
        <select
          value={filters.containerId ?? ""}
          onChange={(e) =>
            onContainerChange(e.target.value === "" ? null : e.target.value)
          }
          className="w-full rounded border border-gray-700 bg-gray-800 px-2 py-1.5 text-sm text-white outline-none focus:ring-1 focus:ring-gray-600"
        >
          <option value="">Todos</option>
          {containers.map((c) => (
            <option key={c.id} value={c.id}>
              {c.name}
            </option>
          ))}
        </select>
      </section>

      {/* JSON key filters */}
      {activeKeys.length > 0 && (
        <section>
          <h3 className="mb-1.5 text-xs font-semibold uppercase tracking-wider text-gray-500">
            Filtros JSON
          </h3>
          <div className="flex flex-col gap-2">
            {activeKeys.map((key) => {
              const values = keyValues[key] ?? [];
              if (values.length === 0) return null;
              return (
                <div key={key}>
                  <label className="mb-0.5 block text-xs text-gray-400">
                    {key}
                  </label>
                  <select
                    value={filters.keyFilters[key] ?? ""}
                    onChange={(e) => onKeyFilterChange(key, e.target.value)}
                    className="w-full rounded border border-gray-700 bg-gray-800 px-2 py-1.5 text-sm text-white outline-none focus:ring-1 focus:ring-gray-600"
                  >
                    <option value="">Todos</option>
                    {values.map((v) => (
                      <option key={v} value={v}>
                        {v}
                      </option>
                    ))}
                  </select>
                </div>
              );
            })}
          </div>
        </section>
      )}
    </aside>
  );
}
