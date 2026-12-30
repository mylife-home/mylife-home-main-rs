import React, { FunctionComponent, useMemo } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';
import Box from '@mui/material/Box';
import Typography from '@mui/material/Typography';

import { UiControlTextContextItemData } from '../../../../../api/project-manager';
import { getComponentsMap, getPluginsMap } from '../../../../../store/ui-designer/selectors';
import TestValueEditor from './test-value-editor';
import { useTextValueDetails } from '../control-text-value';

const Value = styled('div')(({ theme }) => ({
  marginTop: theme.spacing(4),
  display: 'flex',
  flexDirection: 'row',
  alignItems: 'center',

  '& > :last-child': {
    flex: 1,
  },
}));

const TestPanel: FunctionComponent<{ format: string; context: UiControlTextContextItemData[], updateTestValue: (index: number, testValue: any) => void }> = ({ format, context, updateTestValue }) => {
  const contextData = useContextData(context);
  const { compileError, runtimeError, result } = useTextValueDetails(format, context);

  return (
    <Box sx={{ p: 2 }}>
      {compileError && (
        <Typography variant="h6" color="error">Erreur de compilation : {compileError.message}</Typography>
      )}
      {runtimeError && (
        <Typography variant="h6" color="error">Erreur d'exécution : {runtimeError.message}</Typography>
      )}
      {!compileError && !runtimeError && (
        <Typography variant="h6">Sortie : "{result}"</Typography>
      )}

      {contextData.map((item, index) => (
        <React.Fragment key={index} >
          <Value>
            <Typography sx={{ width: 80 }}>{item.id}</Typography>
            <TestValueEditor value={item.testValue} onChange={value => updateTestValue(index, value)} valueType={item.valueType} />
          </Value>
          {item.valueType && (
            <Typography sx={{ ml: 4 }} variant="caption">{`${item.componentId}.${item.componentState} - ${item.valueType}`}</Typography>
          )}
        </React.Fragment>
      ))}
    </Box>
  );
};

export default TestPanel;

function useContextData(context: UiControlTextContextItemData[]) {
  // TODO: move that into selector on control "getControlTextContextData(state, controlId)"
  const componentsMap = useSelector(getComponentsMap);
  const pluginsMap = useSelector(getPluginsMap);

  return useMemo(() => context.map(item => {
    const component = item.componentId ? componentsMap[item.componentId] : undefined;
    const members = component && pluginsMap[component.plugin].members;
    const state = item.componentState ? members?.[item.componentState] : undefined;
    return { ...item, valueType: state?.valueType };
  }), [context, componentsMap, pluginsMap]);
}
