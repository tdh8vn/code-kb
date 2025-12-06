import { useState } from 'react'
import { Layout } from '@/components/layout'
import { ProjectList, CreateProjectModal } from '@/components/project'
import { Button } from '@/components/ui'
import { FolderPlus } from 'lucide-react'

export function DashboardPage() {
  const [isCreateModalOpen, setIsCreateModalOpen] = useState(false)

  return (
    <Layout showSidebar={false}>
      <div className="max-w-7xl mx-auto">
        {/* Header */}
        <div className="flex items-center justify-between mb-6">
          <div>
            <h1 className="text-2xl font-bold text-gray-900">Projects</h1>
            <p className="mt-1 text-sm text-gray-500">
              Manage your code analysis projects
            </p>
          </div>
          <Button onClick={() => setIsCreateModalOpen(true)}>
            <FolderPlus className="h-4 w-4 mr-2" />
            New Project
          </Button>
        </div>

        {/* Project List */}
        <ProjectList onCreateNew={() => setIsCreateModalOpen(true)} />

        {/* Create Project Modal */}
        <CreateProjectModal
          open={isCreateModalOpen}
          onOpenChange={setIsCreateModalOpen}
        />
      </div>
    </Layout>
  )
}
