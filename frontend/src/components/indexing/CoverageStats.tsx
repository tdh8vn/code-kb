// Coverage Stats component for Index Plan page
// Displays parser type breakdown and language statistics

import { useMemo } from 'react'
import type { IndexPlanStats, ParserType } from '@/types/project'
import { getLanguageIcon, getLanguageColorClasses } from '@/constants/language'

export interface ParserTypeStats {
  builtin: number
  custom: number
  dynamic: number
  none: number
}

interface CoverageStatsProps {
  stats: IndexPlanStats
  parserTypeStats: ParserTypeStats
  /** Called when user clicks on a parser type stat to filter */
  onFilterByType?: (type: ParserType | 'all') => void
  /** Currently active filter */
  activeFilter?: ParserType | 'all'
}

// Helper to check if value is LanguageStats object or just a number (old format)
function isLanguageStats(value: unknown): value is { files: number; bytes: number; processor?: string } {
  return typeof value === 'object' && value !== null && 'files' in value
}

export function CoverageStats({
  stats,
  parserTypeStats,
  onFilterByType,
  activeFilter = 'all',
}: CoverageStatsProps) {
  const formatBytes = (bytes: number): string => {
    if (!bytes || isNaN(bytes)) return '0 B'
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  const totalBytes = stats.total_bytes ?? stats.total_size_bytes ?? 0

  // Normalize language stats
  const normalizedLanguages = useMemo(() => {
    return Object.entries(stats.by_language).map(([lang, value]) => {
      if (isLanguageStats(value)) {
        return { lang, files: value.files, bytes: value.bytes, processor: value.processor }
      } else {
        return { lang, files: value as number, bytes: 0, processor: undefined }
      }
    })
  }, [stats.by_language])

  const sortedLanguages = useMemo(() => {
    return normalizedLanguages.sort((a, b) => b.files - a.files).slice(0, 10)
  }, [normalizedLanguages])

  const handleStatClick = (type: ParserType | 'all') => {
    if (onFilterByType) {
      onFilterByType(activeFilter === type ? 'all' : type)
    }
  }

  const statCardClass = (type: ParserType | 'all', bgColor: string) => {
    const isActive = activeFilter === type
    return `text-center p-2 rounded cursor-pointer transition-all ${bgColor} ${
      isActive ? 'ring-2 ring-offset-1 ring-gray-400' : 'hover:ring-1 hover:ring-gray-300'
    }`
  }

  return (
    <div className="bg-white rounded-lg border border-gray-200 p-4">
      {/* Main stats row */}
      <div className="flex items-center justify-between mb-4">
        <h3 className="text-sm font-medium text-gray-700">Coverage Stats</h3>
        <span className="text-sm text-gray-500">{formatBytes(totalBytes)} total</span>
      </div>

      {/* Parser type breakdown - clickable for filtering */}
      <div className="grid grid-cols-5 gap-2 mb-4">
        <div
          className={statCardClass('all', 'bg-gray-50')}
          onClick={() => handleStatClick('all')}
          title="Show all files"
        >
          <div className="text-2xl font-bold text-gray-900">{stats.total_files}</div>
          <div className="text-xs text-gray-500">Total</div>
        </div>
        <div
          className={statCardClass('builtin', 'bg-blue-50')}
          onClick={() => handleStatClick('builtin')}
          title="Filter by Built-in parsers"
        >
          <div className="text-2xl font-bold text-blue-700">{parserTypeStats.builtin}</div>
          <div className="text-xs text-blue-600 flex items-center justify-center gap-1">
            <span>🔵</span> Built-in
          </div>
        </div>
        <div
          className={statCardClass('custom', 'bg-purple-50')}
          onClick={() => handleStatClick('custom')}
          title="Filter by Custom rules"
        >
          <div className="text-2xl font-bold text-purple-700">{parserTypeStats.custom}</div>
          <div className="text-xs text-purple-600 flex items-center justify-center gap-1">
            <span>🟣</span> Custom
          </div>
        </div>
        <div
          className={statCardClass('dynamic', 'bg-orange-50')}
          onClick={() => handleStatClick('dynamic')}
          title="Filter by Dynamic node types"
        >
          <div className="text-2xl font-bold text-orange-700">{parserTypeStats.dynamic}</div>
          <div className="text-xs text-orange-600 flex items-center justify-center gap-1">
            <span>🟠</span> Dynamic
          </div>
        </div>
        <div
          className={statCardClass('none', 'bg-gray-50')}
          onClick={() => handleStatClick('none')}
          title="Filter by files without parser"
        >
          <div className="text-2xl font-bold text-gray-500">{parserTypeStats.none}</div>
          <div className="text-xs text-gray-500 flex items-center justify-center gap-1">
            <span>⚪</span> None
          </div>
        </div>
      </div>

      {/* Language tags */}
      {sortedLanguages.length > 0 && (
        <div className="flex flex-wrap gap-1.5 pt-3 border-t border-gray-100">
          <span className="text-xs text-gray-500 mr-1">By Language:</span>
          {sortedLanguages.map((langStats) => {
            const hasProcessor = !!langStats.processor
            return (
              <span
                key={langStats.lang}
                className={`inline-flex items-center gap-1 text-xs px-1.5 py-0.5 rounded ${getLanguageColorClasses(langStats.lang)} ${!hasProcessor ? 'ring-1 ring-amber-400' : ''}`}
                title={
                  hasProcessor
                    ? `${langStats.lang}: ${langStats.files} files (${langStats.processor})`
                    : `${langStats.lang}: ${langStats.files} files (no parser)`
                }
              >
                {getLanguageIcon(langStats.lang)}
                <span className="font-medium">{langStats.files}</span>
                {!hasProcessor && <span className="text-amber-600">!</span>}
              </span>
            )
          })}
        </div>
      )}
    </div>
  )
}
