import { Route, Routes } from 'react-router'
import { Layout } from './components/Layout/Layout'
import { LandingPage } from './pages/Landing/LandingPage'
import { NotFoundPage } from './pages/NotFound/NotFoundPage'
import { UserPage } from './pages/User/UserPage'

export function App() {
  return (
    <Routes>
      <Route element={<Layout />}>
        <Route index element={<LandingPage />} />
        <Route path="users/:username" element={<UserPage />} />
        <Route path="*" element={<NotFoundPage />} />
      </Route>
    </Routes>
  )
}
