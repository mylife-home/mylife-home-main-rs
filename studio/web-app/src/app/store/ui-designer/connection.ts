import { createProjectConnection } from '../common/project-connection';
import { updateUiDesignerTab } from '../tabs/actions';
import { TabType } from '../tabs/types';
import { setNotifier, clearAllNotifiers, removeOpenedProject, updateProject } from './actions';
import { hasOpenedProjects, getOpenedProject, getOpenedProjectsIdAndProjectIdList, getOpenedProjectIdByNotifierId } from './selectors';

export default createProjectConnection({
  projectType: 'ui',
  tabType: TabType.UI_DESIGNER,
  hasOpenedProjects,
  getOpenedProject,
  getOpenedProjectsIdAndProjectIdList,
  getOpenedProjectIdByNotifierId,
  setNotifier,
  clearAllNotifiers,
  removeOpenedProject,
  updateProject,
  updateTab: updateUiDesignerTab,
});
