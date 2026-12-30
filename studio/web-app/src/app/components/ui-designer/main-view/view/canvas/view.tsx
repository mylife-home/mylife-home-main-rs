import { FunctionComponent, CSSProperties, useMemo } from 'react';
import { useSelector } from 'react-redux';
import { darken, styled } from '@mui/material/styles';
import Box from '@mui/material/Box';

import Image from '../../common/image';
import { useViewState, useControlState, useTemplateInstanceState } from '../view-state';
import { useTextValue } from '../control-text-value';
import type { UiControlTextData } from '../../../../../api/project-manager';
import { AppState } from '../../../../../store/types';
import { getControl, getStylesMap, getTemplateInstance, getTemplate } from '../../../../../store/ui-designer/selectors';
import { UiWindow } from '../../../../../store/ui-designer/types';

const wrapperOptions = { shouldForwardProp: (prop: PropertyKey) => prop !== 'noPadding' && prop !== 'selected' };

const Wrapper = styled('div', wrapperOptions)<{ noPadding?: boolean; selected: boolean }>(({ theme, noPadding, selected }) => ({
  height: '100%',
  width: '100%',
  border: `1px solid ${selected ? theme.palette.primary.main : theme.palette.divider}`,

  // Note: must match UI render
  padding: noPadding ? 0 : 2,
  // display: 'table-cell',
  // verticalAlign: 'middle',

  // For text children
  fontSize: 16,
  lineHeight: 1.5,
  fontWeight: 400,
}));

// Note: must match UI render
const imageStyle = {
  height: '100%',
  width: '100%',
  margin: 'auto',
};

const ContentImage = styled(Image)(imageStyle);
const EmptyContent = styled('div')(imageStyle);

const TemplateElement = styled('div')(({ theme }) => ({
  position: 'absolute',
  border: `1px solid ${theme.palette.divider}`,
}));

export const CanvasViewView = () => {
  const { viewType, view, selected } = useViewState();
  const window = viewType === 'window' ? view as UiWindow : null;
  const style = useObjectStyle(window?.style || []);

  return (
    <Wrapper selected={selected} style={style}>
      {window && (
        <ContentImage resource={window.backgroundResource} />
      )}
    </Wrapper>
  );
};

export const CanvasControlView: FunctionComponent<{ id: string }> = ({ id }) => {
  const { control, selected } = useControlState(id);
  const style = useObjectStyle(control.style);

  return (
    <Wrapper selected={selected} style={style}>
      <ControlContent id={id} />
    </Wrapper>
  );
};

const TextView: FunctionComponent<{ text: UiControlTextData }> = ({ text }) => {
  const value = useTextValue(text);
  return (
    <Box component="p" sx={{ m: 'auto' /* must match UI render */ }}>
      {value}
    </Box>
  )
}

export const CanvasControlCreationView: FunctionComponent = () => {
  return (
    <Wrapper selected>
      <EmptyContent />
    </Wrapper>
  );
}

export const CanvasTemplateInstanceView: FunctionComponent<{ id: string }> = ({ id }) => {
  const { template, selected } = useTemplateInstanceState(id);

  return (
    <Wrapper selected={selected} noPadding>
      <InstanceContent id={template.id} />
    </Wrapper>
  );
};

const ControlItem: FunctionComponent<{ id: string }> = ({ id }) => {
  const control = useSelector((state: AppState) => getControl(state, id));
  const style = useObjectStyle(control.style);

  return (
    <TemplateElement style={{ ...style, height: control.height, width: control.width, left: control.x, top: control.y }}>
      <ControlContent id={id} />
    </TemplateElement>
  );
};

const ControlContent: FunctionComponent<{ id: string }> = ({ id }) => {
  const control = useSelector((state: AppState) => getControl(state, id));

  return control.text ? (
    <TextView text={control.text} />
  ) : (
    <ContentImage resource={control.display?.defaultResource} />
  );
};

const TemplateInstanceItem: FunctionComponent<{ id: string }> = ({ id }) => {
  const templateInstance = useSelector((state: AppState) => getTemplateInstance(state, id));
  const template = useSelector((state: AppState) => getTemplate(state, templateInstance.templateId));

  return (
    <TemplateElement style={{ height: template.height, width: template.width, left: templateInstance.x, top: templateInstance.y }}>
      <TemplateContent id={templateInstance.templateId} />
    </TemplateElement>
  );
};

const TemplateContent: FunctionComponent<{ className?: string; id: string }> = ({ className, id }) => {
  const template = useSelector((state: AppState) => getTemplate(state, id));

  return (
    <Box className={className} sx={{ height: '100%', width: '100%', position: 'relative' }}>
      {template.templates.map(id => (
        <TemplateInstanceItem key={id} id={id} />
      ))}

      {template.controls.map(id => (
        <ControlItem key={id} id={id} />
      ))}
    </Box>
  )
};

const InstanceContent = styled(TemplateContent)(({ theme }) => ({
  background: darken(theme.palette.background.paper, 0.03),
  opacity: 0.5,
}));

function useObjectStyle(style: string[]) {
  const stylesMap = useSelector(getStylesMap);

  return useMemo(() => {
    const result: CSSProperties = {};

    // Note: merge may not happen like in browser
    for (const id of style) {
      const { properties } = stylesMap[id];
      Object.assign(result, properties);
    }

    return result;

  }, [style, stylesMap]);
}
