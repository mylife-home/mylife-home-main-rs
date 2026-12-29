import React, { FunctionComponent, useCallback, useMemo } from 'react';
import { useSelector } from 'react-redux';
import { makeStyles } from 'tss-react/mui';
import FormControl from '@mui/material/FormControl';
import Select, { SelectChangeEvent } from '@mui/material/Select';
import MenuItem from '@mui/material/MenuItem';
import IconButton from '@mui/material/IconButton';
import SettingsIcon from '@mui/icons-material/Settings';

import { useAppDispatch } from '../../lib/use-app-dispatch';
import { useTabPanelId } from '../../lib/tab-panel';
import { AppState } from '../../../store/types';
import { activateView } from '../../../store/core-designer/actions';
import { getTemplateIds, getTemplatesMap, getActiveTemplateId } from '../../../store/core-designer/selectors';
import { useManagementDialog } from './management-dialog';

const useStyles = makeStyles({ name: 'template-selector' })((theme) => ({
  container: {
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',
  },
  select: {
    margin: theme.spacing(2),
    flex: 1,
  },
  config: {
  },
}));

// Note: this will not collide as template ids will be "projectId:templateId"
const MAIN_VIEW = 'main';

const TemplateSelector: FunctionComponent<{ className?: string; }> = ({ className }) => {
  const { classes, cx } = useStyles();
  const { templates, activeViewId, activateView } = useConnect();
  const showManagementDialog = useManagementDialog();

  const handleChange = (e: SelectChangeEvent) => {
    const { value } = e.target;
    const viewId = value === MAIN_VIEW ? null : value;
    activateView(viewId);
  };

  return (
    <div className={cx(classes.container, className)}>
      <FormControl className={classes.select}>
        <Select
          value={activeViewId || MAIN_VIEW}
          label="Template"
          onChange={handleChange}
        >
          <MenuItem value={MAIN_VIEW}>{`<Vue principale>`}</MenuItem>

          {templates.map(({ id, templateId: label }) => (
            <MenuItem key={id} value={id}>{label}</MenuItem>
          ))}
        </Select>
      </FormControl>

      <IconButton className={classes.config} onClick={showManagementDialog}>
        <SettingsIcon />
      </IconButton>
    </div>
  );
};

export default TemplateSelector;

function useConnect() {
  const tabId = useTabPanelId();
  const dispatch = useAppDispatch();

  const templatesMap = useSelector(getTemplatesMap);
  const templateIds = useSelector((state: AppState) => getTemplateIds(state, tabId));
  const templates = useMemo(() => templateIds.map(id => templatesMap[id]), [templateIds, templatesMap]);

  return {
    templates,
    activeViewId: useSelector((state: AppState) => getActiveTemplateId(state, tabId)),
    activateView: useCallback((templateId: string) => dispatch(activateView({ tabId, templateId })), [tabId, dispatch]),
  };
}