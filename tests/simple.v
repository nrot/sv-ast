module test (
        input wire clk,
        input reset,
        input [7:0] data,
        output valid,
        output reg [7:0]ot
    )

    reg [3:0] short;
    reg one,two;
    
    wire test_lgc;
    assign test_lgc = clk & reset;

    always @(posedge clk) begin

    end 
    
    endmodule