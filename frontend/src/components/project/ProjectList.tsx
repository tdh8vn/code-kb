import { useProjects } from '@/hooks/useProjects'
import { ProjectCard } from './ProjectCard'
import { SkeletonCard } from '@/components/ui/Skeleton'
import { AlertCircle, FolderPlus } from 'lucide-react'
import { Button } from '@/components/ui'

interface ProjectListProps {
  onCreateNew: () => void
}

export function ProjectList({ onCreateNew }: ProjectListProps) {
  const { data: projects, isLoading, error } = useProjects()

  if (isLoading) {
    return (
      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        {Array.from({ length: 6 }).map((_, i) => (
          <SkeletonCard key={i} lines={2} />
        ))}
      </div>
    )
  }

  if (error) {
    return (
      <div className="bg-red-50 border border-red-200 rounded-lg p-6 text-center">
        <AlertCircle className="h-10 w-10 text-red-500 mx-auto mb-3" />
        <h3 className="text-lg font-medium text-red-800">Failed to load projects</h3>
        <p className="mt-1 text-sm text-red-600">
          {error instanceof Error ? error.message : 'An unexpected error occurred'}
        </p>
      </div>
    )
  }

  if (!projects || projects.length === 0) {
    return (
      <div className="bg-white border border-gray-200 rounded-lg p-12 text-center">
        <FolderPlus className="h-12 w-12 text-gray-400 mx-auto mb-4" />
        <h3 className="text-lg font-medium text-gray-900">No projects yet</h3>
        <p className="mt-1 text-sm text-gray-500 mb-6">
          Get started by creating your first code analysis project.
        </p>
        <Button onClick={onCreateNew}>
          <FolderPlus className="h-4 w-4 mr-2" />
          Create Your First Project
        </Button>
      </div>
    )
  }

  return (
    <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
      {projects.map((project) => (
        <ProjectCard key={project.id} project={project} />
      ))}
    </div>
  )
}
