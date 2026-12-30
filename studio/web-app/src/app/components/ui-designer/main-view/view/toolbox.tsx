import React, { FunctionComponent, useMemo } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';
import Box from '@mui/material/Box';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import Slider, { SliderProps } from '@mui/material/Slider';
import Typography from '@mui/material/Typography';
import Divider from '@mui/material/Divider';
import Menu from '@mui/material/Menu';
import ListItem from '@mui/material/ListItem';
import ListItemIcon from '@mui/material/ListItemIcon';
import ListItemText from '@mui/material/ListItemText';
import ListSubheader from '@mui/material/ListSubheader';

import { ImageIcon, TextIcon, TemplateIcon } from '../../../lib/icons';
import QuickAccess from '../../../lib/quick-access';
import { useTabSelector } from '../../../lib/use-tab-selector';
import { useSelection, useCreateControl, useCreateTemplateInstance, Selection, useSelectableElementList, useViewType, useViewId } from './view-state';
import { useControlCreatable, useTemplateInstanceCreatable } from './canvas/dnd';
import { useSnapEditor } from './snap';
import PropertiesWindow from './properties/window';
import PropertiesTemplate from './properties/template';
import PropertiesControl from './properties/control';
import PropertiesTemplateInstance from './properties/template-instance';
import { AppState } from '../../../../store/types';
import { UiViewType } from '../../../../store/ui-designer/types';
import { getTemplatesIds, getTemplate } from '../../../../store/ui-designer/selectors';

const Root = styled('div')({
  position: 'absolute',
  left: 0,
  right: 0,
  top: 0,
  bottom: 0,

  display: 'flex',
  flexDirection: 'column',
  alignItems: 'stretch',
});

const SnapEditorRoot = styled('div')(({ theme }) => ({
  flex: 1,
  margin: theme.spacing(2),
  display: 'flex',
  flexDirection: 'column',
  alignItems: 'center',
}));

const NewItem = styled(ListItem)(({ theme }) => ({
  paddingTop: theme.spacing(1.5),
  paddingBottom: theme.spacing(1.5),
}));

const DragSource = styled(IconButton)(({ theme }) => ({
  margin: 0,
  padding: 0,
  color: theme.palette.success.main,
  cursor: 'copy',
}));

const Toolbox: FunctionComponent = () => {
  const selection = useSelection();
  const viewType = useViewType();

  return (
    <Root>
      <Elements />
      <Divider />
      <Box sx={{ flex: 1, overflowY: 'auto' }}>
        {getProperties(viewType, selection)}
      </Box>
    </Root>
  );
};

export default Toolbox;

const Elements: FunctionComponent = () => {
  const { elementsList, selectElement } = useSelectableElementList();

  return (
    <Box sx={{ display: 'flex', flexDirection: 'row', alignItems: 'center' }}>
      <NewElement />
      <SnapEditor />
      <QuickAccess sx={{ m: 2, flex: 1 }} list={elementsList} onSelect={selectElement} />
    </Box>
  );
};

const NewElement: FunctionComponent = () => {
  const [anchorEl, setAnchorEl] = React.useState<null | HTMLElement>(null);
  const templatesIds = useTabSelector(getTemplatesIds);
  const viewType = useViewType();
  const viewId = useViewId();

  const usableTemplatesIds = useMemo(() => {
    switch (viewType) {
      case 'window':
        return templatesIds;
      case 'template':
        return templatesIds.filter(id => id !== viewId);
    }
  }, [templatesIds, viewType, viewId]);

  const handleClick = (event: React.MouseEvent<HTMLButtonElement>) => {
    setAnchorEl(event.currentTarget);
  };

  const handleClose = () => {
    setAnchorEl(null);
  };

  return (
    <>
      <Tooltip title="Ajouter un contrôle ou un template">
        <IconButton sx={{ color: 'success.main' }} onClick={handleClick}>
          <ImageIcon fontSize="large" />
        </IconButton>
      </Tooltip>

      <Menu anchorEl={anchorEl} open={!!anchorEl} onClose={handleClose}>
        <ListSubheader>
          {`Contrôles`}
        </ListSubheader>

        <NewControlMenuItem type='display' onClose={handleClose} />
        <NewControlMenuItem type='text' onClose={handleClose} />

        {usableTemplatesIds.length > 0 && (
          <ListSubheader>
            {`Templates`}
          </ListSubheader>
        )}

        {usableTemplatesIds.map(templateId => (
          <NewTemplateInstanceMenuItem key={templateId} templateId={templateId} onClose={handleClose} />
        ))}
      </Menu>
    </>
  );
};

const NewControlMenuItem: FunctionComponent<{ type: 'display' | 'text'; onClose: () => void; }> = ({ type, onClose }) => {
  const onCreate = useCreateControl(type);
  const ref = useControlCreatable(onCreate);

  return (
    <NewItem>
      <ListItemIcon>
        <Tooltip title="Drag and drop sur la fenêtre pour ajouter un contrôle">
          <DragSource disableRipple ref={ref} onMouseDown={onClose}>
            {type === 'display' && (
              <ImageIcon />
            )}

            {type === 'text' && (
              <TextIcon />
            )}
          </DragSource>
        </Tooltip>
      </ListItemIcon>
      <ListItemText>
        {type === 'display' && (
          <>Type image</>
        )}

        {type === 'text' && (
          <>Type texte</>
        )}
      </ListItemText>
    </NewItem>
  );
};

const NewTemplateInstanceMenuItem: FunctionComponent<{ templateId: string; onClose: () => void; }> = ({ templateId, onClose }) => {
  const onCreate = useCreateTemplateInstance(templateId);
  const template = useSelector((state: AppState) => getTemplate(state, templateId));

  const size = useMemo(() => {
    const { width, height } = template;
    return { width, height };
  }, [template.width, template.height]);

  const ref = useTemplateInstanceCreatable(size, onCreate);

  return (
    <NewItem>
      <ListItemIcon>
        <Tooltip title="Drag and drop sur la fenêtre pour ajouter un template">
          <DragSource disableRipple ref={ref} onMouseDown={onClose}>
            <TemplateIcon />
          </DragSource>
        </Tooltip>
      </ListItemIcon>
      <ListItemText>
        {template.templateId}
      </ListItemText>
    </NewItem>
  );
};

type Mark = Extract<SliderProps['marks'], readonly unknown[]>[number];

const MARKS = buildMarks();

const SnapEditor: FunctionComponent = () => {
  const { value, setValue } = useSnapEditor();

  return (
    <SnapEditorRoot>
      <Typography gutterBottom>Grille de positionnement</Typography>
      <Box sx={{ width: '100%', px: 4 }}>
        <Slider value={value} onChange={(e, newValue) => setValue(newValue as number)} min={1} max={20} marks={MARKS} valueLabelDisplay="auto" />
      </Box>
    </SnapEditorRoot>
  );
};

function buildMarks() {
  const visibleMarks = new Set([1, 5, 10, 15, 20]);
  const marks: Mark[] = [];

  for (let index = 1; index <= 20; ++index) {
    const mark: Mark = { value: index };
    if (visibleMarks.has(index)) {
      mark.label = index.toString();
    }

    marks.push(mark);
  }

  return marks;
}

function getProperties(viewType: UiViewType, selection: Selection) {
  switch (selection.type) {
    case 'view':
      switch (viewType) {
        case 'window':
          return <PropertiesWindow />;
        case 'template':
          return <PropertiesTemplate />;
      }
    case 'control':
      return <PropertiesControl id={selection.id} />;
    case 'template-instance':
      return <PropertiesTemplateInstance id={selection.id} />;
  }
}
