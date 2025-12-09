import { cn } from '@/lib/utils'
import { CheckCircle, Circle, Loader2 } from 'lucide-react'
import type { IndexingJobStatus } from '@/types/project'

interface Stage {
  id: IndexingJobStatus
  label: string
  description: string
}

const stages: Stage[] = [
  { id: 'queued', label: 'Queued', description: 'Waiting in queue' },
  { id: 'running', label: 'Starting', description: 'Initializing indexing job' },
  { id: 'parsing', label: 'Parsing', description: 'Analyzing source code AST' },
  { id: 'dynamic_nodes', label: 'Dynamic Nodes', description: 'Processing non-indexed files' },
  { id: 'enriching', label: 'Enriching', description: 'Adding LLM metadata' },
  { id: 'embedding', label: 'Embedding', description: 'Generating vectors' },
  { id: 'finalizing', label: 'Finalizing', description: 'Building graph indexes' },
  { id: 'completed', label: 'Completed', description: 'Ready to query' },
]

interface StageIndicatorProps {
  currentStatus: IndexingJobStatus
  className?: string
}

export function StageIndicator({ currentStatus, className }: StageIndicatorProps) {
  const currentIndex = stages.findIndex((s) => s.id === currentStatus)
  const isFailed = currentStatus === 'failed'

  return (
    <div className={cn('space-y-2', className)}>
      {stages.map((stage, index) => {
        const isCompleted = index < currentIndex || currentStatus === 'completed'
        const isCurrent = stage.id === currentStatus && !isFailed
        const isPending = index > currentIndex && !isFailed

        return (
          <div key={stage.id} className="flex items-center gap-3">
            {/* Icon */}
            <div
              className={cn(
                'flex-shrink-0 w-8 h-8 rounded-full flex items-center justify-center',
                isCompleted && 'bg-green-100',
                isCurrent && 'bg-blue-100',
                isPending && 'bg-gray-100',
                isFailed && index === currentIndex && 'bg-red-100'
              )}
            >
              {isCompleted && (
                <CheckCircle className="h-5 w-5 text-green-600" />
              )}
              {isCurrent && (
                <Loader2 className="h-5 w-5 text-blue-600 animate-spin" />
              )}
              {isPending && (
                <Circle className="h-5 w-5 text-gray-400" />
              )}
              {isFailed && index === currentIndex && (
                <span className="text-red-600 font-bold">!</span>
              )}
            </div>

            {/* Label and description */}
            <div className="flex-1 min-w-0">
              <p
                className={cn(
                  'text-sm font-medium',
                  isCompleted && 'text-green-700',
                  isCurrent && 'text-blue-700',
                  isPending && 'text-gray-500',
                  isFailed && index === currentIndex && 'text-red-700'
                )}
              >
                {stage.label}
              </p>
              <p className="text-xs text-gray-500 truncate">{stage.description}</p>
            </div>

            {/* Connection line */}
            {index < stages.length - 1 && (
              <div
                className={cn(
                  'absolute left-4 top-8 w-0.5 h-4',
                  isCompleted ? 'bg-green-300' : 'bg-gray-200'
                )}
              />
            )}
          </div>
        )
      })}
    </div>
  )
}

// Compact horizontal version
export function StageIndicatorCompact({ currentStatus, className }: StageIndicatorProps) {
  const currentIndex = stages.findIndex((s) => s.id === currentStatus)
  const isFailed = currentStatus === 'failed'

  return (
    <div className={cn('flex items-center', className)}>
      {stages.slice(0, -1).map((stage, index) => {
        const isCompleted = index < currentIndex || currentStatus === 'completed'
        const isCurrent = stage.id === currentStatus && !isFailed

        return (
          <div key={stage.id} className="flex items-center">
            {/* Dot */}
            <div
              className={cn(
                'w-3 h-3 rounded-full',
                isCompleted && 'bg-green-500',
                isCurrent && 'bg-blue-500 animate-pulse',
                !isCompleted && !isCurrent && 'bg-gray-300',
                isFailed && stage.id === currentStatus && 'bg-red-500'
              )}
              title={stage.label}
            />
            {/* Connector */}
            {index < stages.length - 2 && (
              <div
                className={cn(
                  'w-8 h-0.5',
                  isCompleted ? 'bg-green-500' : 'bg-gray-300'
                )}
              />
            )}
          </div>
        )
      })}
    </div>
  )
}
