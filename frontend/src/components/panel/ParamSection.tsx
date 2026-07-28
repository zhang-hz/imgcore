import { makeStyles, tokens, Accordion, AccordionItem, AccordionHeader, AccordionPanel } from '@fluentui/react-components';
import type { FunctionComponent, ReactNode } from 'react';

const useStyles = makeStyles({
  root: {
    borderBottom: `1px solid ${tokens.colorNeutralStroke2}`,
  },
  header: {
    fontSize: tokens.fontSizeBase200,
    fontWeight: tokens.fontWeightSemibold,
    color: tokens.colorNeutralForeground2,
    padding: `${tokens.spacingVerticalXS} ${tokens.spacingHorizontalM}`,
    textTransform: 'uppercase',
    letterSpacing: '0.3px',
  },
  content: {
    display: 'flex',
    flexDirection: 'column',
  },
});

export interface ParamSectionProps {
  title: string;
  defaultOpen?: boolean;
  children: ReactNode;
}

export const ParamSection: FunctionComponent<ParamSectionProps> = ({
  title,
  defaultOpen = true,
  children,
}) => {
  const styles = useStyles();

  return (
    <Accordion defaultOpenItems={defaultOpen ? [title] : []} data-testid="param-section">
      <AccordionItem value={title}>
        <AccordionHeader size="small">{title}</AccordionHeader>
        <AccordionPanel>
          <div className={styles.content}>
            {children}
          </div>
        </AccordionPanel>
      </AccordionItem>
    </Accordion>
  );
};
