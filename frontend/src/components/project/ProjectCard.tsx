import { Link } from 'react-router-dom'
import type { Project } from '@/types/project'
import { cn } from '@/lib/utils'
import {
  FolderOpen,
  Clock,
  CheckCircle,
  AlertCircle,
  Loader2,
  Upload,
} from 'lucide-react'
import { formatDistanceToNow } from 'date-fns'

interface ProjectCardProps {
  project: Project
}

const statusConfig: Record<string, { label: string; color: string; icon: typeof FolderOpen }> = {
  created: {
    label: 'Created',
    color: 'bg-gray-100 text-gray-700',
    icon: FolderOpen,
  },
  uploading: {
    label: 'Uploading',
    color: 'bg-blue-100 text-blue-700',
    icon: Upload,
  },
  uploaded: {
    label: 'Uploaded',
    color: 'bg-indigo-100 text-indigo-700',
    icon: CheckCircle,
  },
  indexing: {
    label: 'Indexing',
    color: 'bg-purple-100 text-purple-700',
    icon: Loader2,
  },
  indexed: {
    label: 'Indexed',
    color: 'bg-green-100 text-green-700',
    icon: CheckCircle,
  },
  error: {
    label: 'Error',
    color: 'bg-red-100 text-red-700',
    icon: AlertCircle,
  },
  deleted: {
    label: 'Deleted',
    color: 'bg-gray-100 text-gray-500',
    icon: FolderOpen,
  },
}

const defaultStatus = {
  label: 'Unknown',
  color: 'bg-gray-100 text-gray-500',
  icon: FolderOpen,
}

export function ProjectCard({ project }: ProjectCardProps) {
  const status = statusConfig[project.status] || defaultStatus
  const StatusIcon = status.icon

  return (
    <Link
      to={`/projects/${project.id}`}
      className="block bg-white rounded-lg border border-gray-200 p-6 hover:border-blue-300 hover:shadow-md transition-all"
    >
      <div className="flex items-start justify-between">
        <div className="flex-1 min-w-0">
          <h3 className="text-lg font-semibold text-gray-900 truncate">
            {project.name}
          </h3>
          {project.description && (
            <p className="mt-1 text-sm text-gray-500 line-clamp-2">
              {project.description}
            </p>
          )}
        </div>
        <span
          className={cn(
            'inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-xs font-medium ml-4 flex-shrink-0',
            status.color
          )}
        >
          <StatusIcon
            className={cn(
              'h-3 w-3',
              project.status === 'indexing' && 'animate-spin'
            )}
          />
          {status.label}
        </span>
      </div>

      <div className="mt-4 flex items-center text-sm text-gray-500">
        <Clock className="h-4 w-4 mr-1" />
        <span>
          Updated {formatDistanceToNow(new Date(project.updated_at), { addSuffix: true })}
        </span>
      </div>
    </Link>
  )
}
