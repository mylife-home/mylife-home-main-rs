import { FunctionComponent, PropsWithChildren, useState, useCallback, useMemo, useRef, useEffect } from 'react';
import { useSelector } from 'react-redux';
import { alpha, styled, CSSObject, Theme } from '@mui/material/styles';
import { orange } from '@mui/material/colors';
import List from '@mui/material/List';
import ListItem from '@mui/material/ListItem';
import ListItemButton from '@mui/material/ListItemButton';
import ListItemIcon from '@mui/material/ListItemIcon';
import ListItemText from '@mui/material/ListItemText';
import Collapse from '@mui/material/Collapse';
import IconButton from '@mui/material/IconButton';
import Tooltip from '@mui/material/Tooltip';
import ExpandLess from '@mui/icons-material/ExpandLess';
import ExpandMore from '@mui/icons-material/ExpandMore';

import { useAppDispatch } from '../../lib/use-app-dispatch';
import { useShallowSelector } from '../../lib/use-shallow-selector';
import { ComponentIcon } from '../../lib/icons';
import { useTabSelector } from '../../lib/use-tab-selector';
import { useTabPanelId } from '../../lib/tab-panel';
import { useFireAsync } from '../../lib/use-error-handling';
import { Deferred } from '../../lib/deferred';
import { useCreatable } from '../component-creation-dnd';
import { AppState } from '../../../store/types';
import { type Plugin, CoreToolboxDisplay, Position, ComponentDefinition } from '../../../store/core-designer/types';
import { getInstanceIds, getInstance, getPlugin, getComponentIds, getComponentsMap, getActiveTemplateId, getInstanceStats, getPluginStats, getTemplate, getTemplateStats, getUsableTemplates } from '../../../store/core-designer/selectors';
import { setComponent } from '../../../store/core-designer/actions';
import { InstanceMenuButton, PluginMenuButton, TemplateMenuButton } from './menus';
import { useSelectComponent } from '../selection';

interface RowProps {
  indent?: number;
  unused?: boolean;
  external?: boolean;
}

const rowOptions = { shouldForwardProp: (prop: PropertyKey) => prop !== 'indent' && prop !== 'unused' && prop !== 'external' };

const rowStyle = ({ theme, indent, unused, external }: RowProps & { theme: Theme }): CSSObject => ({
  paddingLeft: indent ? theme.spacing(8 * indent) : undefined,
  opacity: unused ? 0.6 : undefined,
  backgroundColor: external ? alpha(orange[300], 0.1) : undefined,
});

const Row = styled(ListItem, rowOptions)<RowProps>(rowStyle);
const RowButton = styled(ListItemButton, rowOptions)<RowProps>(rowStyle);

const Toolbox: FunctionComponent = () => {
  const instances = useTabSelector(getInstanceIds);

  return (
    <List sx={{ overflowY: 'auto' }}>
      <Templates />

      {instances.map((id) => (
        <Instance key={id} id={id} display="show" />
      ))}

      <Hidden>
        {instances.map((id) => (
          <Instance key={id} id={id} display="hide" />
        ))}
      </Hidden>
    </List>
  );
};

export default Toolbox;

const Hidden: FunctionComponent<PropsWithChildren> = ({ children }) => {
  const [open, setOpen] = useState(false);

  const handleClick = () => {
    setOpen(!open);
  };

  return (
    <>
      <ListItemButton onClick={handleClick}>
        <ListItemIcon>{open ? <ExpandLess /> : <ExpandMore />}</ListItemIcon>
        <ListItemText primary="Cachés" />
      </ListItemButton>

      <Collapse in={open} timeout="auto" unmountOnExit>
        {children}
      </Collapse>
    </>
  );
};

const Templates: FunctionComponent = () => {
  const [open, setOpen] = useState(true);
  const ids = useShallowSelector(getUsableTemplates, useTabPanelId());

  const handleClick = () => {
    setOpen(!open);
  };

  if (!ids.length) {
    // No template
    return null;
  }

  return (
    <>
      <ListItemButton onClick={handleClick}>
        <ListItemIcon>{open ? <ExpandLess /> : <ExpandMore />}</ListItemIcon>

        <ListItemText primary='Templates' />
      </ListItemButton>

      <Collapse in={open} timeout="auto" unmountOnExit>
        <List component="div" disablePadding>
          {ids.map((id) => (
            <Template key={id} id={id} />
          ))}
        </List>
      </Collapse>
    </>
  );
};

const Template: FunctionComponent<{ id: string }> = ({ id }) => {
  const template = useSelector(useCallback((state: AppState) => getTemplate(state, id), [id]));
  const definition: ComponentDefinition = useMemo(() => ({ type: 'template', id }), [id]);
  const stats = useShallowSelector(getTemplateStats, id);

  return (
    <Row
      indent={1}
      unused={stats.use === 'unused'}
      secondaryAction={<TemplateMenuButton id={template.id} />}
    >
      <ListItemIcon>
        <DragButton definition={definition} />
      </ListItemIcon>

      <ListItemText primary={template.templateId} />
    </Row>
  );

}

const Instance: FunctionComponent<{ id: string; display: CoreToolboxDisplay }> = ({ id, display }) => {
  const [open, setOpen] = useState(true);
  const instance = useSelector(useCallback((state: AppState) => getInstance(state, id), [id]));
  const stats = useShallowSelector(getInstanceStats, id);

  switch (display) {
    case 'show':
      if (!stats.hasShown) {
        return null;
      }
      break;

    case 'hide':
      if (!stats.hasHidden) {
        return null;
      }
      break;
  }

  const handleClick = () => {
    setOpen(!open);
  };

  return (
    <>
      <ListItem
        disablePadding
        secondaryAction={<InstanceMenuButton id={instance.id} />}
      >
        <RowButton onClick={handleClick} indent={display === 'show' ? 0 : 1} unused={stats.use === 'unused'} external={stats.use === 'external'}>
          <ListItemIcon>{open ? <ExpandLess /> : <ExpandMore />}</ListItemIcon>

          <ListItemText primary={instance.instanceName} />
        </RowButton>
      </ListItem>

      <Collapse in={open} timeout="auto" unmountOnExit>
        <List component="div" disablePadding>
          {instance.plugins.map((pluginId) => (
            <Plugin key={pluginId} id={pluginId} display={display} />
          ))}
        </List>
      </Collapse>
    </>
  );
};

const Plugin: FunctionComponent<{ id: string; display: CoreToolboxDisplay }> = ({ id, display }) => {
  const plugin = useSelector(useCallback((state: AppState) => getPlugin(state, id), [id]));
  const stats = useShallowSelector(getPluginStats, id);
  const definition: ComponentDefinition = useMemo(() => ({ type: 'plugin', id }), [id]);

  if (display !== plugin.toolboxDisplay) {
    return null;
  }

  return (
    <Row
      indent={display === 'show' ? 1 : 2}
      unused={stats.use === 'unused'}
      external={stats.use === 'external'}
      secondaryAction={<PluginMenuButton id={plugin.id} />}
    >
      <ListItemIcon>
        <DragButton definition={definition} />
      </ListItemIcon>

      <ListItemText primary={`${plugin.module}.${plugin.name}`} secondary={plugin.description} />
    </Row>
  );
};

const DragButton: FunctionComponent<{ definition: ComponentDefinition }> = ({ definition }) => {
  const create = useCreate(definition);
  const { ref } = useCreatable(definition, create);

  return (
    <Tooltip title="Drag and drop sur le canvas pour ajouter un composant">
      <IconButton disableRipple sx={{ color: 'success.main', cursor: 'copy', m: -3 /* balances the ripple padding */ }} ref={ref}>
        <ComponentIcon />
      </IconButton>
    </Tooltip>
  );
};

function useCreate(definition: ComponentDefinition) {
  const tabId = useTabPanelId();
  const templateId = useSelector((state: AppState) => getActiveTemplateId(state, tabId));
  const dispatch = useAppDispatch();
  const makeNewId = useMakeNewId(!!templateId);
  const selectComponent = useSelectComponent();
  const fireAsync = useFireAsync();
  const waitForComponentId = useWaitForComponentId();

  return useCallback(
    async (position: Position) =>
      fireAsync(async () => {
        const componentId = makeNewId();
        await dispatch(setComponent({ templateId, componentId, definition, position }));
        const id = `${tabId}:${templateId || ''}:${componentId}`;
        await waitForComponentId(id);
        selectComponent(id);
      }),
    [fireAsync, dispatch, tabId, templateId, definition, makeNewId]
  );
}

function useMakeNewId(isTemplate: boolean) {
  const componentIds = useTabSelector(getComponentIds);
  const componentsMap = useSelector(getComponentsMap);
  const set = useMemo(() => new Set(componentIds.map(id => componentsMap[id].componentId)), [componentIds, componentsMap]);

  return useCallback(() => {
    const prefix = isTemplate ? '{{id}}-' : '';

    for (let i = 1; ; ++i) {
      const candidate = `${prefix}new-${i}`;
      if (!set.has(candidate)) {
        return candidate;
      }
    }
  }, [set, isTemplate]);
}

/**
 * Wait for a component id to be present in the store
 */ 
function useWaitForComponentId() {
  // FIXME
  const componentIds = useTabSelector(getComponentIds);
  const set = useMemo(() => new Set(componentIds), [componentIds]);

  const updateHandlerRef = useRef<(set: Set<string>) => void>(null);

  useEffect(() => {
    const updateHandler = updateHandlerRef.current;
    if (updateHandler) {
      updateHandler(set);
    }
  }, [set]);

  return useCallback(
    (componentId: string) => {
      const deferred = new Deferred<void>();

      const updateHandler = (set: Set<string>) => {
        if (set.has(componentId)) {
          updateHandlerRef.current = null;
          deferred.resolve();
        }
      };

      updateHandlerRef.current = updateHandler;

      return deferred.promise;
    },
    [updateHandlerRef]
  );
}
