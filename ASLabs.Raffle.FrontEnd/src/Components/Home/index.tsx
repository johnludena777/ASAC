import React from "react";
import Text from "../Shared/Text";
import TextBox from "../Shared/TextBox";
import StyledButton from "../Shared/StyledButton";
import StyledCheckbox from "../Shared/StyledCheckbox";

const Home: React.FC = () => {
    return (
        <>
            <StyledCheckbox heart circle></StyledCheckbox>
            <StyledButton secondary circle toTop></StyledButton>
            <StyledButton square profile></StyledButton>
            <StyledButton chooseNFT></StyledButton>
            <Text subtext size="xl">
                Raffle
            </Text>
            <StyledButton>
                <Text>View Raffle</Text>
            </StyledButton>
            <StyledButton secondary>
                <Text>View Raffle</Text>
            </StyledButton>
            <StyledButton tertiary>
                <Text>View Raffle</Text>
            </StyledButton>
            <StyledButton light>
                <Text>View Raffle</Text>
            </StyledButton>
            <TextBox justifyRight>
                Hello sdgsd sdogijsoi sodughoi sodigsoid oisudgosi oifhsdgosdjg
            </TextBox>
            <TextBox tertiary justifyCenter>
                Hello sdgsd sdogijsoi sodughoi sodigsoid oisudgosi oifhsdgosdjg
            </TextBox>
            <TextBox secondary>
                Hello sdgsd sdogijsoi sodughoi sodigsoid oisudgosi oifhsdgosdjg
            </TextBox>
            <TextBox arrow>Hello sdgsd sdogijsoi sodughoi sodigsoid oisudgosi oifhsdgosdjg</TextBox>
        </>
    );
};

export default Home;
