import { createProjectConnection } from '../common/project-connection';
import { updateCoreDesignerTab } from '../tabs/actions';
import { TabType } from '../tabs/types';
import { setNotifier, clearAllNotifiers, removeOpenedProject, updateProject } from './actions';
import { hasOpenedProjects, getOpenedProject, getOpenedProjectsIdAndProjectIdList, getOpenedProjectIdByNotifierId } from './selectors';

export default createProjectConnection({
  projectType: 'core',
  tabType: TabType.CORE_DESIGNER,
  hasOpenedProjects,
  getOpenedProject,
  getOpenedProjectsIdAndProjectIdList,
  getOpenedProjectIdByNotifierId,
  setNotifier,
  clearAllNotifiers,
  removeOpenedProject,
  updateProject,
  updateTab: updateCoreDesignerTab,
});
