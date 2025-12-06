import { useEffect, useRef, useState } from 'react'
import { cn } from '@/lib/utils'
import { ChevronDown, ChevronUp } from 'lucide-react'

export interface LogEntry {
  id: string
  timestamp: string
  level: 'info' | 'warning' | 'error' | 'success'
  message: string
}

interface ActivityLogProps {
  logs: LogEntry[]
  maxHeight?: number
  autoScroll?: boolean
  className?: string
}

const levelStyles = {
  info: 'text-blue-600',
  warning: 'text-yellow-600',
  error: 'text-red-600',
  success: 'text-green-600',
}

const levelBadgeStyles = {
  info: 'bg-blue-100 text-blue-700',
  warning: 'bg-yellow-100 text-yellow-700',
  error: 'bg-red-100 text-red-700',
  success: 'bg-green-100 text-green-700',
}

export function ActivityLog({
  logs,
  maxHeight = 400,
  autoScroll = true,
  className,
}: ActivityLogProps) {
  const containerRef = useRef<HTMLDivElement>(null)
  const [isCollapsed, setIsCollapsed] = useState(false)
  const [shouldAutoScroll, setShouldAutoScroll] = useState(autoScroll)

  // Auto-scroll to bottom when new logs arrive
  useEffect(() => {
    if (shouldAutoScroll && containerRef.current) {
      containerRef.current.scrollTop = containerRef.current.scrollHeight
    }
  }, [logs, shouldAutoScroll])

  // Detect manual scroll
  const handleScroll = () => {
    if (!containerRef.current) return
    const { scrollTop, scrollHeight, clientHeight } = containerRef.current
    const isAtBottom = scrollHeight - scrollTop - clientHeight < 10
    setShouldAutoScroll(isAtBottom)
  }

  const formatTimestamp = (timestamp: string) => {
    const date = new Date(timestamp)
    return date.toLocaleTimeString('en-US', {
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
    })
  }

  return (
    <div className={cn('bg-white rounded-lg border border-gray-200', className)}>
      {/* Header */}
      <div
        className="flex items-center justify-between p-3 border-b border-gray-200 cursor-pointer hover:bg-gray-50"
        onClick={() => setIsCollapsed(!isCollapsed)}
      >
        <h4 className="text-sm font-medium text-gray-700">Activity Log</h4>
        <div className="flex items-center gap-2">
          <span className="text-xs text-gray-500">{logs.length} entries</span>
          {isCollapsed ? (
            <ChevronDown className="h-4 w-4 text-gray-500" />
          ) : (
            <ChevronUp className="h-4 w-4 text-gray-500" />
          )}
        </div>
      </div>

      {/* Log entries */}
      {!isCollapsed && (
        <div
          ref={containerRef}
          onScroll={handleScroll}
          className="overflow-y-auto font-mono text-xs"
          style={{ maxHeight }}
        >
          {logs.length === 0 ? (
            <div className="p-4 text-center text-gray-500">
              No activity yet. Start indexing to see logs.
            </div>
          ) : (
            <div className="divide-y divide-gray-100">
              {logs.map((log) => (
                <div
                  key={log.id}
                  className={cn(
                    'flex items-start gap-2 p-2 hover:bg-gray-50',
                    log.level === 'error' && 'bg-red-50'
                  )}
                >
                  <span className="text-gray-400 flex-shrink-0">
                    {formatTimestamp(log.timestamp)}
                  </span>
                  <span
                    className={cn(
                      'px-1.5 py-0.5 rounded text-[10px] font-medium uppercase flex-shrink-0',
                      levelBadgeStyles[log.level]
                    )}
                  >
                    {log.level}
                  </span>
                  <span className={cn('flex-1', levelStyles[log.level])}>
                    {log.message}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  )
}
