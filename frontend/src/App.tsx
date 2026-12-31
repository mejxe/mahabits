import { Route, Routes } from 'react-router'
import { Layout } from './components/Layout/Layout'
import { GoalPage } from './pages/Goal/GoalPage'
import { LandingPage } from './pages/Landing/LandingPage'
import { NotFoundPage } from './pages/NotFound/NotFoundPage'
import { UserPage } from './pages/User/UserPage'

export function App() {
  return (
    <Routes>
      <Route element={<Layout />}>
        <Route index element={<LandingPage />} />
        <Route path="users/:username" element={<UserPage />} />
        <Route path="users/:username/:goalId" element={<GoalPage />} />
        <Route path="*" element={<NotFoundPage />} />
      </Route>
    </Routes>
  )
}
